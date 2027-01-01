"""Synthetic-only tests: no service or user account is contacted."""

import unittest
from unittest.mock import Mock

from scripts.issue3_probe import (
    CallBudget,
    LimitExceeded,
    MAX_BYTES,
    MAX_CALLS,
    OperationState,
    Result,
    SyntheticWriteSession,
    compare_bytes,
    may_cleanup,
    may_write,
    remaining_request_timeout,
    validate_input,
)


class SyntheticProbeTests(unittest.TestCase):
    def test_byte_boundary_below_equal_and_over(self):
        for size in (MAX_BYTES - 1, MAX_BYTES):
            self.assertEqual(len(validate_input("x" * (size - 2))), size)
        with self.assertRaises(LimitExceeded):
            validate_input("x" * (MAX_BYTES - 1))

    def test_depth_boundary_below_equal_and_over(self):
        for depth in (7, 8):
            value = 1
            for _ in range(depth):
                value = [value]
            self.assertTrue(validate_input(value))
        with self.assertRaises(LimitExceeded):
            validate_input([[[[[[[[[]]]]]]]]])

    def test_deep_and_cyclic_inputs_fail_before_serialization(self):
        value = []
        for _ in range(100_000):
            value = [value]
        with self.assertRaises(LimitExceeded):
            validate_input(value)
        cycle = []
        cycle.append(cycle)
        with self.assertRaises(LimitExceeded):
            validate_input(cycle)
        shared = [1]
        self.assertTrue(validate_input([shared, shared]))

    def test_call_budget_and_cleanup_reservation(self):
        budget = CallBudget()
        reservation = budget.reserve()
        for _ in range(MAX_CALLS - 1):
            budget.take()
        with self.assertRaises(LimitExceeded):
            budget.take()
        budget.take_reserved(reservation)
        with self.assertRaises(LimitExceeded):
            budget.take()

    def test_time_control_and_exact_deadline(self):
        self.assertEqual(remaining_request_timeout(0, controllable=True), 30)
        self.assertEqual(remaining_request_timeout(299, controllable=True), 1)
        self.assertIsNone(remaining_request_timeout(0, controllable=False))
        with self.assertRaises(LimitExceeded):
            remaining_request_timeout(300, controllable=False)
        with self.assertRaises(ValueError):
            remaining_request_timeout(-1, controllable=True)

    def test_complete_bytes_must_match_in_length_and_content(self):
        self.assertEqual(compare_bytes(b"abc", b"abc", complete=True, observed_size=3),
                         Result.MATCH)
        self.assertEqual(compare_bytes(b"abc", b"abd", complete=True, observed_size=3),
                         Result.MISMATCH)
        self.assertEqual(compare_bytes(b"abc", b"ab", complete=True, observed_size=2),
                         Result.MISMATCH)

    def test_incomplete_or_unmeasurable_response_is_indeterminate(self):
        for complete, size, returned in ((False, 2, b"ab"), (True, None, b"abc"),
                                         (True, 4, b"abc"), (True, 3, None)):
            with self.subTest(complete=complete, size=size, returned=returned):
                self.assertEqual(compare_bytes(b"abc", returned, complete=complete,
                                               observed_size=size), Result.INDETERMINATE)
        self.assertEqual(compare_bytes(b"x", b"x" * (MAX_BYTES + 1), complete=True,
                                       observed_size=MAX_BYTES + 1), Result.INDETERMINATE)

    def test_lost_write_response_does_not_retry_or_delete_unknown_target(self):
        remote = Mock()
        remote.write.side_effect = TimeoutError("synthetic lost response")
        session = SyntheticWriteSession(remote)
        with self.assertRaises(TimeoutError):
            session.write(b'"synthetic"')
        self.assertIs(session.state, OperationState.UNKNOWN)
        with self.assertRaises(RuntimeError):
            session.write(b'"synthetic"')
        with self.assertRaises(RuntimeError):
            session.cleanup(identity_confirmed=False, remote_state_confirmed=False)
        remote.write.assert_called_once_with(b'"synthetic"')
        remote.cleanup.assert_not_called()
        self.assertTrue(may_write(OperationState.NOT_STARTED))

    def test_confirmed_synthetic_write_cleanup_flow(self):
        remote = Mock()
        remote.write.return_value = True
        remote.cleanup.return_value = True
        session = SyntheticWriteSession(remote)
        session.write(b'"synthetic"')
        self.assertIs(session.state, OperationState.CONFIRMED)
        with self.assertRaises(RuntimeError):
            session.cleanup(identity_confirmed=True, remote_state_confirmed=False)
        session.cleanup(identity_confirmed=True, remote_state_confirmed=True)
        self.assertIs(session.state, OperationState.CLEANED)
        remote.cleanup.assert_called_once_with()

    def test_write_requires_explicit_success(self):
        for returned, expected in ((True, OperationState.CONFIRMED),
                                   (False, OperationState.FAILED),
                                   (None, OperationState.UNKNOWN),
                                   (1, OperationState.UNKNOWN),
                                   ({"ok": True}, OperationState.UNKNOWN)):
            with self.subTest(returned=returned):
                remote = Mock()
                remote.write.return_value = returned
                session = SyntheticWriteSession(remote)
                session.write(b'"synthetic"')
                self.assertIs(session.state, expected)

    def test_cleanup_requires_explicit_success(self):
        for returned, expected in ((True, OperationState.CLEANED),
                                   (False, OperationState.CLEANUP_FAILED),
                                   (None, OperationState.CLEANUP_UNKNOWN),
                                   (1, OperationState.CLEANUP_UNKNOWN)):
            with self.subTest(returned=returned):
                remote = Mock()
                remote.write.return_value = True
                remote.cleanup.return_value = returned
                session = SyntheticWriteSession(remote)
                session.write(b'"synthetic"')
                session.cleanup(identity_confirmed=True, remote_state_confirmed=True)
                self.assertIs(session.state, expected)

    def test_write_boundary_rejects_oversized_before_connector(self):
        remote = Mock()
        session = SyntheticWriteSession(remote)
        with self.assertRaises(LimitExceeded):
            session.write(b"x" * (MAX_BYTES + 1))
        self.assertIs(session.state, OperationState.NOT_STARTED)
        self.assertEqual(session.budget.calls, 0)
        remote.write.assert_not_called()
        remote.write.return_value = True
        session.write(b'"' + b"x" * (MAX_BYTES - 2) + b'"')
        remote.write.assert_called_once()

    def test_write_reserves_cleanup_call_before_connector(self):
        remote = Mock()
        budget = CallBudget(calls=MAX_CALLS - 1)
        session = SyntheticWriteSession(remote, budget)
        with self.assertRaises(LimitExceeded):
            session.write(b'"synthetic"')
        self.assertEqual(budget.calls, MAX_CALLS - 1)
        self.assertIs(session.state, OperationState.NOT_STARTED)
        remote.write.assert_not_called()

    def test_cleanup_reservation_survives_intermediate_call(self):
        remote = Mock()
        remote.write.return_value = True
        remote.cleanup.return_value = True
        budget = CallBudget(calls=MAX_CALLS - 2)
        session = SyntheticWriteSession(remote, budget)
        session.write(b'"synthetic"')
        with self.assertRaises(LimitExceeded):
            budget.take()
        session.cleanup(identity_confirmed=True, remote_state_confirmed=True)
        self.assertEqual(budget.calls, MAX_CALLS)
        self.assertIs(session.state, OperationState.CLEANED)
        remote.cleanup.assert_called_once_with()

    def test_cleanup_reservation_survives_allowed_intermediate_call(self):
        remote = Mock()
        remote.write.return_value = True
        remote.cleanup.return_value = True
        budget = CallBudget(calls=MAX_CALLS - 3)
        session = SyntheticWriteSession(remote, budget)
        session.write(b'{}')
        budget.take()
        with self.assertRaises(LimitExceeded):
            budget.take()
        session.cleanup(identity_confirmed=True, remote_state_confirmed=True)
        self.assertEqual(budget.calls, MAX_CALLS)

    def test_failed_write_releases_reservation_unknown_retains_it(self):
        for returned, can_use_slot in ((False, True), (None, False)):
            with self.subTest(returned=returned):
                remote = Mock()
                remote.write.return_value = returned
                budget = CallBudget(calls=MAX_CALLS - 2)
                session = SyntheticWriteSession(remote, budget)
                session.write(b'{}')
                if can_use_slot:
                    budget.take()
                    self.assertEqual(budget.calls, MAX_CALLS)
                else:
                    with self.assertRaises(LimitExceeded):
                        budget.take()
                    with self.assertRaises(RuntimeError):
                        session.cleanup(identity_confirmed=False, remote_state_confirmed=False)
                    remote.cleanup.assert_not_called()

    def test_exception_retains_reservation_and_cleanup_failure_consumes_it(self):
        remote = Mock()
        remote.write.side_effect = TimeoutError("response lost")
        budget = CallBudget(calls=MAX_CALLS - 2)
        session = SyntheticWriteSession(remote, budget)
        with self.assertRaises(TimeoutError):
            session.write(b'{}')
        with self.assertRaises(LimitExceeded):
            budget.take()
        self.assertIs(session.state, OperationState.UNKNOWN)
        self.assertEqual(budget.calls, MAX_CALLS - 1)

        remote2 = Mock()
        remote2.write.return_value = True
        remote2.cleanup.return_value = False
        budget2 = CallBudget(calls=MAX_CALLS - 2)
        session2 = SyntheticWriteSession(remote2, budget2)
        session2.write(b'{}')
        session2.cleanup(identity_confirmed=True, remote_state_confirmed=True)
        self.assertIs(session2.state, OperationState.CLEANUP_FAILED)
        self.assertEqual(budget2.calls, MAX_CALLS)
        with self.assertRaises(LimitExceeded):
            budget2.take()
        with self.assertRaises(RuntimeError):
            session2.cleanup(identity_confirmed=True, remote_state_confirmed=True)

    def test_invalid_or_excessively_nested_json_never_calls_connector(self):
        remote = Mock()
        session = SyntheticWriteSession(remote)
        for payload in (b"not-json", b'\xff', b'NaN'):
            with self.subTest(payload=payload), self.assertRaises(ValueError):
                session.write(payload)
        with self.assertRaises(LimitExceeded):
            session.write(b"[" * 9 + b"0" + b"]" * 9)
        self.assertIs(session.state, OperationState.NOT_STARTED)
        self.assertEqual(session.budget.calls, 0)
        remote.write.assert_not_called()
        remote.write.return_value = True
        valid = b"[" * 8 + b"0" + b"]" * 8
        session.write(valid)
        remote.write.assert_called_once_with(valid)

    def test_cleanup_only_after_confirmed_identity_and_remote_state(self):
        remote = Mock()
        self.assertFalse(may_cleanup(OperationState.CONFIRMED, identity_confirmed=True,
                                     remote_state_confirmed=False))
        if may_cleanup(OperationState.CONFIRMED, identity_confirmed=True,
                       remote_state_confirmed=True):
            remote.cleanup()
        remote.cleanup.assert_called_once_with()


if __name__ == "__main__":
    unittest.main()
