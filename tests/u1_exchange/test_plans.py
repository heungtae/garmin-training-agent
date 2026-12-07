from copy import deepcopy
from dataclasses import replace
import unittest

from src.u1_exchange.documents import SCHEMA_PREFIX, ValidationError, validate_document
from src.u1_exchange.numeric_period import QualifiedZone
from src.u1_exchange.plans import (
    PublicationScope, ResultEvidence, check_revision, validate_disposition, validate_disposition_impact, validate_plan,
    validate_plan_declaration, validate_receipt,
)
from test_analysis import FIXTURES, LIMITS, SEOUL, raw


def document(contract, body):
    return validate_document(raw(body), f"{SCHEMA_PREFIX}{contract}:1.0.0", LIMITS)


class PlansTests(unittest.TestCase):
    def setUp(self):
        self.base = deepcopy(FIXTURES["PLAN"])
        self.plan = document("C05", self.base)
        self.policy = document("C04", FIXTURES["POLICY"])
        self.declaration = document("C06", FIXTURES["DECLARATION"])
        self.artifact = self.declaration.body["evidenceLocator"]["sourceArtifact"]
        self.zones = {SEOUL.key: QualifiedZone(self.base["timingPolicy"]["tzdbVersion"], SEOUL)}

    def test_complete_plan_and_unqualified_declaration(self):
        self.assertEqual(len(validate_plan(self.plan, self.policy, self.zones)), 1)
        self.assertEqual(validate_plan_declaration(self.plan, self.declaration, self.artifact, self.policy),
                         "APPROVAL_PROFILE_UNQUALIFIED")
        with self.assertRaisesRegex(ValidationError, "DEPENDENCY_UNQUALIFIED"):
            validate_plan(self.plan, self.policy, {})

    def test_any_content_change_invalidates_approval_binding(self):
        for field in ("description", "assumption", "extension"):
            body = deepcopy(self.base)
            if field == "description":
                body["goal"]["objective"] += " revised"
            elif field == "assumption":
                body["assumptions"].append("synthetic assumption")
            else:
                body["extensions"] = {"x_note": "synthetic note"}
            with self.subTest(field=field), self.assertRaisesRegex(ValidationError, "CONTENT_MISMATCH"):
                validate_plan_declaration(document("C05", body), self.declaration, self.artifact, self.policy)

    def test_wrong_subject_action_policy_or_target(self):
        for field, value, code in (
            ("claimedSubjectRef", "other-synthetic", "DATA_INVALID"),
            ("policyDigest", "sha256:" + "1" * 64, "CONTENT_MISMATCH"),
            ("targetDigest", "sha256:" + "2" * 64, "CONTENT_MISMATCH"),
            ("authorizedActions", ["CANCEL_PUBLICATION"], "DATA_INVALID"),
        ):
            body = {**self.declaration.body, field: value}
            with self.subTest(field=field), self.assertRaisesRegex(ValidationError, code):
                validate_plan_declaration(self.plan, document("C06", body), self.artifact, self.policy)

    def test_inconsistent_sessions_week_coverage_and_duration(self):
        for change in ("duplicate", "date", "zero", "week", "rest", "fixed"):
            body = deepcopy(self.base)
            if change == "duplicate":
                body["sessions"].append(deepcopy(body["sessions"][0]))
            elif change == "date":
                body["sessions"][0]["date"] = "2027-01-11"
            elif change == "zero":
                body["sessions"][0]["expectedDuration"]["value"] = "0"
            elif change == "week":
                body["weeklyObjectives"][0]["weekStart"] = "2027-01-05"
            elif change == "rest":
                body["restDates"].pop()
            else:
                body["goal"]["fixedActivities"].append(
                    {"sport": "running", "description": "synthetic", "date": "2027-01-04",
                     "weekday": "MO", "from": "06:30", "to": "07:10"})
            with self.subTest(change=change), self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
                validate_plan(document("C05", body), self.policy, self.zones)

        body = deepcopy(self.base)
        body["goal"]["targetDate"] = "0001-01-01"
        body["period"].update(startInclusive="0001-01-01", endExclusive="0001-01-02")
        body["weeklyObjectives"][0]["weekStart"] = "0001-01-01"
        body["sessions"][0]["date"] = "0001-01-01"
        body["restDates"] = []
        boundary = document("C05", body)
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID.*sessions.localTime"):
            validate_plan(boundary, self.policy, self.zones)

    def test_revision_conflicts_preserve_last_valid_document(self):
        new_body = {**self.base, "versionId": "new", "previousPlanDigest": self.plan.digest,
                    "changeReason": "synthetic revision", "assumptions": ["synthetic change"]}
        candidate = document("C05", new_body)
        read = ("synthetic-store", "synthetic-object", "version", candidate.digest)
        base_versions = {self.base["versionId"]: self.plan.digest}
        self.assertIsNone(check_revision(candidate, self.plan, base_versions, [], read, read).code)
        for versions, siblings, after, code in (
            (base_versions, ["sibling"], read, "REMOTE_CONFLICT"),
            ({**base_versions, "new": "other-digest"}, [], read, "CONTENT_MISMATCH"),
            (base_versions, [], (*read[:2], "changed", candidate.digest), "REMOTE_CONFLICT"),
            ({**base_versions, "new": candidate.digest}, [], read, "REMOTE_CONFLICT"),
        ):
            result = check_revision(candidate, self.plan, versions, siblings, read, after)
            self.assertEqual(result.code, code)
            self.assertIs(result.last_valid, self.plan)
        changed_timing = {**new_body, "timingPolicy": {**new_body["timingPolicy"], "defaultLocalTime": "06:40"}}
        candidate = document("C05", changed_timing)
        read = (*read[:3], candidate.digest)
        result = check_revision(candidate, self.plan, base_versions, [], read, read, zones=self.zones)
        self.assertEqual(result.code, "CONTENT_MISMATCH")
        self.assertIs(result.last_valid, self.plan)

    def test_disposition_scope_excludes_completed_sessions_and_holds_approval(self):
        request = document("C07", FIXTURES["DISPOSITION"])
        artifact = {**self.artifact, "digest": request.digest}
        claim = document("C06", {**self.declaration.body, "documentKind": "DISPOSITION",
                                 "targetDigest": request.digest, "authorizedActions": ["CANCEL_PUBLICATION"],
                                 "evidenceLocator": {**self.declaration.body["evidenceLocator"],
                                                     "sourceArtifact": artifact}})
        identifiers = {self.base["sessions"][0]["sessionId"]}
        self.assertEqual(validate_disposition(request, claim, artifact, self.plan, self.policy,
                                              future_managed_ids=identifiers),
                         (identifiers, "APPROVAL_PROFILE_UNQUALIFIED"))
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
            validate_disposition(request, claim, artifact, self.plan, self.policy, future_managed_ids=set())

    def test_replacement_requires_a_complete_plan_and_separate_declaration(self):
        cases = (
            ("normal", None), ("zero", "DATA_INVALID.*sessions"),
            ("same_version", "CONTENT_MISMATCH.*sessionVersionId"),
            ("added_outside", "APPROVAL_UNVERIFIED.*replacementPlan"), ("added_approved", None),
            ("removed_outside", "DATA_INVALID.*impact.sessionIds"), ("removed_inside", None),
            ("clock_same_version", "CONTENT_MISMATCH.*sessionVersionId"),
            ("clock_outside", "DATA_INVALID.*impact.sessionIds"), ("clock_approved", None),
        )
        for scenario, error in cases:
            with self.subTest(scenario=scenario):
                current_body = deepcopy(self.base)
                extra = deepcopy(self.base["sessions"][0])
                extra.update(sessionId="extra", sessionVersionId="extra-v1", localTime="07:30")
                if scenario.startswith("removed"):
                    current_body["sessions"].append(extra)
                current = document("C05", current_body)
                body = deepcopy(current_body)
                body.update(versionId="new", previousPlanDigest=current.digest, changeReason="synthetic")
                session = body["sessions"][0]
                policy = self.policy
                if scenario.startswith("clock"):
                    policy_body = policy.body
                    policy_body["policyRevision"] = "clock-revision"
                    policy_body["timingPolicy"].update(defaultLocalTime="06:40",
                                                       policyRevision=policy_body["policyRevision"])
                    policy = document("C04", policy_body)
                    body.update(timingPolicy=policy_body["timingPolicy"], policyDigest=policy.digest)
                if scenario not in {"same_version", "clock_same_version"}:
                    session.update(sessionVersionId="new-session-version")
                if not scenario.startswith("clock"):
                    session["expectedDuration"]["value"] = "0" if scenario == "zero" else "1200"
                if scenario.startswith("removed"):
                    body["sessions"].pop()
                elif scenario.startswith("added"):
                    body["sessions"].append(extra)
                replacement = document("C05", body)
                replacement_artifact = {**self.artifact, "versionRef": "new", "digest": replacement.digest}
                selected = [session["sessionId"]]
                if scenario == "removed_inside":
                    selected.append(extra["sessionId"])
                request = document("C07", {**FIXTURES["DISPOSITION"], "action": "REPLACE",
                                          "expectedPlanDigest": current.digest,
                                          "policyDigest": policy.digest,
                                          "impact": {"scope": "ALL_FUTURE", "sessionIds": []}
                                          if scenario == "clock_outside"
                                          else {"scope": "SELECTED_FUTURE", "sessionIds": selected},
                                          "replacementPlan": replacement_artifact})
                request_artifact = {**self.artifact, "digest": request.digest}
                claim = document("C06", {**self.declaration.body, "documentKind": "DISPOSITION",
                                        "policyDigest": policy.digest,
                                        "targetDigest": request.digest, "authorizedActions": ["REPLACE_PLAN"],
                                        "evidenceLocator": {**self.declaration.body["evidenceLocator"],
                                                            "sourceArtifact": request_artifact}})
                replacement_claim = document("C06", {**self.declaration.body, "targetDigest": replacement.digest,
                                                     "policyDigest": policy.digest,
                                                     "evidenceLocator": {**self.declaration.body["evidenceLocator"],
                                                                         "sourceArtifact": replacement_artifact}})
                args = (request, claim, request_artifact, current, policy)
                kwargs = {"future_managed_ids": {item["sessionId"] for item in current_body["sessions"]},
                          "replacement": (replacement, replacement_claim), "zones": self.zones,
                          "approved_added_session_ids": {"extra"} if scenario == "added_approved" else set()}
                if scenario == "clock_outside":
                    kwargs["future_managed_ids"] = set()
                if error:
                    with self.assertRaisesRegex(ValidationError, error):
                        validate_disposition(*args, **kwargs)
                else:
                    self.assertEqual(validate_disposition(*args, **kwargs),
                                     (frozenset(selected), "APPROVAL_PROFILE_UNQUALIFIED"))

    def test_receipt_success_requires_matching_stage_target_and_evidence(self):
        receipt = document("C08", FIXTURES["RECEIPT"])
        evidence = ResultEvidence(self.base["subjectRef"], receipt.body["workId"], "STORE", "U3",
                                  self.plan.digest, self.base["versionId"], confirmed=True)
        self.assertEqual(validate_receipt(receipt, self.plan, evidence, self.base["versionId"]), "SUCCESS")
        with self.assertRaisesRegex(ValidationError, "REMOTE_CONFLICT"):
            validate_receipt(receipt, self.plan, evidence, "synthetic-other-version")
        wrong_version = replace(evidence, target_version="different-logical-version")
        with self.assertRaisesRegex(ValidationError, "REMOTE_CONFLICT.*versionId"):
            validate_receipt(receipt, self.plan, wrong_version, wrong_version.target_version)
        wrong_stage = ResultEvidence(evidence.subject_ref, evidence.work_id, "RECEIVE", "U2",
                                     evidence.target_digest, evidence.target_version)
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID"):
            validate_receipt(receipt, self.plan, wrong_stage, self.base["versionId"])

        calendar_body = deepcopy(self.base)
        first = calendar_body["sessions"][0]
        calendar_body["sessions"].append({**first, "sessionId": "extra", "sessionVersionId": "extra-v1",
                                          "localTime": "07:30"})
        calendar_target = document("C05", calendar_body)
        validate_plan(calendar_target, self.policy, self.zones)
        ids = (first["sessionId"], "extra")

        def calendar_receipt(states, *, has_success_time=True):
            return document("C08", {
                **receipt.body, "producerUnit": "U2", "stage": "CALENDAR", "state": "PARTIAL",
                "targetDigest": calendar_target.digest,
                "lastSuccessfulAt": receipt.body["lastSuccessfulAt"] if has_success_time else None,
                "sessionResults": [{"sessionId": name, "state": state,
                                    "remoteReference": "synthetic-event" if state == "SUCCESS" else None}
                                   for name, state in zip(ids, states, strict=True)],
            })

        calendar = ResultEvidence(evidence.subject_ref, evidence.work_id, "CALENDAR", "U2",
                                  calendar_target.digest, evidence.target_version,
                                  frozenset(ids), frozenset({ids[0]}),
                                  confirmed_remote_references={ids[0]: "synthetic-event"})
        scope = PublicationScope(calendar_target.digest, calendar.work_id, frozenset(ids))
        for state in ("PENDING", "OUTCOME_UNKNOWN"):
            with self.subTest(state=state), self.assertRaisesRegex(ValidationError, "DATA_INVALID.*state"):
                validate_receipt(calendar_receipt((state, state), has_success_time=False), calendar_target,
                                 calendar, self.base["versionId"], publication_scope=scope)
        self.assertEqual(validate_receipt(calendar_receipt(("SUCCESS", "PENDING")), calendar_target,
                                         calendar, self.base["versionId"], publication_scope=scope), "PARTIAL")
        unbound_partial = document("C08", {
            **calendar_receipt(("SUCCESS", "PENDING")).body, "targetDigest": None,
        })
        with self.assertRaisesRegex(ValidationError, "OUTCOME_UNKNOWN.*targetDigest"):
            validate_receipt(unbound_partial, calendar_target, calendar, self.base["versionId"],
                             publication_scope=scope)
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID.*lastSuccessfulAt"):
            validate_receipt(calendar_receipt(("SUCCESS", "PENDING"), has_success_time=False),
                             calendar_target, calendar, self.base["versionId"], publication_scope=scope)

        connections = {ids[0]: "calendar-event-one", ids[1]: "calendar-event-two"}
        publication = replace(calendar, confirmed=True, confirmed_session_ids=frozenset(ids),
                              confirmed_remote_references=connections)

        def publication_receipt(reported):
            return document("C08", {
                **receipt.body, "producerUnit": "U2", "stage": "CALENDAR", "targetDigest": calendar_target.digest,
                "sessionResults": [{"sessionId": name, "state": "SUCCESS", "remoteReference": reference}
                                   for name, reference in reported.items()],
            })

        complete = publication_receipt(connections)
        self.assertEqual(validate_receipt(complete, calendar_target, publication, self.base["versionId"],
                                          publication_scope=scope), "SUCCESS")
        with self.assertRaisesRegex(ValidationError, "OUTCOME_UNKNOWN.*sessionResults"):
            validate_receipt(complete, calendar_target, publication, self.base["versionId"])
        for field, expected in (("work_id", "workId"), ("plan_digest", "targetDigest")):
            with self.subTest(field=field), self.assertRaisesRegex(ValidationError, f"REMOTE_CONFLICT.*{expected}"):
                validate_receipt(complete, calendar_target, publication, self.base["versionId"],
                                 publication_scope=replace(scope, **{field: "unrelated"}))
        single = frozenset({ids[0]})
        shortened = publication_receipt({ids[0]: connections[ids[0]]})
        single_confirmation = replace(publication, session_ids=single, confirmed_session_ids=single)
        with self.assertRaisesRegex(ValidationError, "OUTCOME_UNKNOWN.*sessionResults"):
            validate_receipt(shortened, calendar_target, single_confirmation, self.base["versionId"],
                             publication_scope=scope)
        self.assertEqual(validate_receipt(shortened, calendar_target, single_confirmation, self.base["versionId"],
                                          publication_scope=replace(scope, session_ids=single)), "SUCCESS")
        swapped = publication_receipt({ids[0]: connections[ids[1]], ids[1]: connections[ids[0]]})
        with self.assertRaisesRegex(ValidationError, "REMOTE_CONFLICT.*remoteReference"):
            validate_receipt(swapped, calendar_target, publication, self.base["versionId"], publication_scope=scope)
        policy_receipt = document("C08", {**complete.body, "targetDigest": self.policy.digest})
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID.*targetDigest"):
            validate_receipt(policy_receipt, self.policy, replace(publication, target_digest=self.policy.digest),
                             self.base["versionId"],
                             publication_scope=replace(scope, plan_digest=self.policy.digest))

        nonexistent = "synthetic-unrelated-session"
        false_success = document("C08", {
            **receipt.body, "producerUnit": "U2", "stage": "CALENDAR",
            "sessionResults": [{"sessionId": nonexistent, "state": "SUCCESS",
                                "remoteReference": "synthetic-event"}],
        })
        false_confirmation = replace(calendar, target_digest=self.plan.digest, confirmed=True,
                                     session_ids=frozenset({nonexistent}),
                                     confirmed_session_ids=frozenset({nonexistent}))
        with self.assertRaisesRegex(ValidationError, "DATA_INVALID.*sessionResults"):
            validate_receipt(false_success, self.plan, false_confirmation, self.base["versionId"])

        for scope in ("SELECTED_FUTURE", "ALL_FUTURE"):
            with self.subTest(scope=scope):
                disposition = document("C07", {
                    **FIXTURES["DISPOSITION"], "expectedPlanDigest": calendar_target.digest,
                    "impact": {"scope": scope, "sessionIds": list(ids) if scope == "SELECTED_FUTURE" else []},
                })
                artifact = {**self.artifact, "digest": disposition.digest}
                declaration = document("C06", {
                    **self.declaration.body, "documentKind": "DISPOSITION",
                    "authorizedActions": ["CANCEL_PUBLICATION"], "targetDigest": disposition.digest,
                    "evidenceLocator": {**self.declaration.body["evidenceLocator"], "sourceArtifact": artifact},
                })
                impact = validate_disposition_impact(disposition, declaration, artifact, calendar_target,
                                                     self.policy, future_managed_ids=set(ids))
                for reported in (ids, ids[:1], (nonexistent,)):
                    disposition_receipt = document("C08", {
                        **false_success.body, "targetDigest": disposition.digest,
                        "sessionResults": [{"sessionId": name, "state": "SUCCESS",
                                            "remoteReference": connections.get(name, "unrelated-event")}
                                           for name in reported],
                    })
                    confirmation = replace(false_confirmation, target_digest=disposition.digest,
                                           session_ids=frozenset(reported),
                                           confirmed_session_ids=frozenset(reported),
                                           confirmed_remote_references=connections)
                    if reported == ids:
                        self.assertEqual(validate_receipt(disposition_receipt, disposition, confirmation,
                                                          self.base["versionId"], disposition_impact=impact),
                                         "SUCCESS")
                        swapped_disposition = document("C08", {
                            **disposition_receipt.body,
                            "sessionResults": [
                                {"sessionId": name, "state": "SUCCESS", "remoteReference": connections[other]}
                                for name, other in zip(ids, reversed(ids), strict=True)
                            ],
                        })
                        with self.assertRaisesRegex(ValidationError, "REMOTE_CONFLICT.*remoteReference"):
                            validate_receipt(swapped_disposition, disposition, confirmation, self.base["versionId"],
                                             disposition_impact=impact)
                        with self.assertRaisesRegex(ValidationError, "OUTCOME_UNKNOWN.*remoteReference"):
                            validate_receipt(disposition_receipt, disposition,
                                             replace(confirmation, confirmed_remote_references=None),
                                             self.base["versionId"], disposition_impact=impact)
                        wrong = replace(confirmation, target_version="wrong-disposition-version")
                        with self.assertRaisesRegex(ValidationError, "REMOTE_CONFLICT.*expectedVersionId"):
                            validate_receipt(disposition_receipt, disposition, wrong, wrong.target_version,
                                             disposition_impact=impact)
                        with self.assertRaisesRegex(ValidationError, "OUTCOME_UNKNOWN.*sessionResults"):
                            validate_receipt(disposition_receipt, disposition, confirmation, self.base["versionId"])
                        wrong_impact = replace(impact, request_digest=self.plan.digest)
                        with self.assertRaisesRegex(ValidationError, "REMOTE_CONFLICT.*targetDigest"):
                            validate_receipt(disposition_receipt, disposition, confirmation,
                                             self.base["versionId"], disposition_impact=wrong_impact)
                    else:
                        with self.assertRaisesRegex(ValidationError, "DATA_INVALID.*sessionResults"):
                            validate_receipt(disposition_receipt, disposition, confirmation,
                                             self.base["versionId"], disposition_impact=impact)
