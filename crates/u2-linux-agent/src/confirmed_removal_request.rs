//! 호출자가 제공하는 제거 요청과 확인 범위의 내부 판정.

use std::collections::BTreeSet;

pub struct MaintenanceRequest<'a, WorkRef> {
    pub maintenance_request_id: &'a str,
    pub request_purpose: &'a str,
    pub affected_object_refs: &'a BTreeSet<WorkRef>,
}

pub struct ConfirmedImpact<'a, WorkRef> {
    pub maintenance_request_id: &'a str,
    pub affected_object_refs: &'a BTreeSet<WorkRef>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnconfirmedReason {
    MissingConfirmation,
    RequestIdMismatch,
    OtherPurpose,
    ScopeMismatch,
    EmptyScope,
    UnresolvedReference,
}

/// 원본 참조 집합의 일치와 호출자가 제공한 참조 해석 결과를 검사한다.
///
/// 호출자는 `WorkRef`의 정렬(`Ord`)과 동등성(`Eq`)이 원본 참조의 식별 기준을
/// 따르도록 해야 한다. 두 집합을 만들 때 원본 참조를 해석된 대상이나 정규화된
/// 값으로 대체하면 안 된다. `resolves`는 원본 참조의 해석 성공 여부만 반환한다.
pub fn validate_confirmed_removal_request<WorkRef: Ord>(
    request: &MaintenanceRequest<'_, WorkRef>,
    confirmation: Option<&ConfirmedImpact<'_, WorkRef>>,
    resolves: impl Fn(&WorkRef) -> bool,
) -> Result<(), UnconfirmedReason> {
    let confirmation = confirmation.ok_or(UnconfirmedReason::MissingConfirmation)?;
    if request.maintenance_request_id.trim().is_empty()
        || request.maintenance_request_id != confirmation.maintenance_request_id
    {
        return Err(UnconfirmedReason::RequestIdMismatch);
    }
    if request.request_purpose != "UNINSTALL" {
        return Err(UnconfirmedReason::OtherPurpose);
    }
    if request.affected_object_refs != confirmation.affected_object_refs {
        return Err(UnconfirmedReason::ScopeMismatch);
    }
    if request.affected_object_refs.is_empty() {
        return Err(UnconfirmedReason::EmptyScope);
    }
    // 원본 집합이 일치하므로 공통 집합의 모든 참조를 한 번씩 해석한다.
    if !request.affected_object_refs.iter().all(resolves) {
        return Err(UnconfirmedReason::UnresolvedReference);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQUEST_ID: &str = "synthetic-request";

    fn request<'a>(refs: &'a BTreeSet<&'static str>) -> MaintenanceRequest<'a, &'static str> {
        MaintenanceRequest {
            maintenance_request_id: REQUEST_ID,
            request_purpose: "UNINSTALL",
            affected_object_refs: refs,
        }
    }

    fn confirmation<'a>(refs: &'a BTreeSet<&'static str>) -> ConfirmedImpact<'a, &'static str> {
        ConfirmedImpact {
            maintenance_request_id: REQUEST_ID,
            affected_object_refs: refs,
        }
    }

    #[test]
    fn same_resolved_original_set_confirms_in_any_order() {
        let requested = BTreeSet::from(["A", "B"]);
        let confirmed = BTreeSet::from(["B", "A"]);
        assert_eq!(
            validate_confirmed_removal_request(
                &request(&requested),
                Some(&confirmation(&confirmed)),
                |reference| matches!(*reference, "A" | "B"),
            ),
            Ok(())
        );
    }

    #[test]
    fn confirmation_is_required_even_when_all_references_resolve() {
        let refs = BTreeSet::from(["A"]);
        assert_eq!(
            validate_confirmed_removal_request(&request(&refs), None, |_| true),
            Err(UnconfirmedReason::MissingConfirmation)
        );
    }

    #[test]
    fn same_scope_on_a_different_request_does_not_confirm() {
        let refs = BTreeSet::from(["A"]);
        let other_request = ConfirmedImpact {
            maintenance_request_id: "synthetic-other-request",
            ..confirmation(&refs)
        };
        assert_eq!(
            validate_confirmed_removal_request(&request(&refs), Some(&other_request), |_| true),
            Err(UnconfirmedReason::RequestIdMismatch)
        );
    }

    #[test]
    fn same_scope_for_another_purpose_does_not_confirm() {
        let refs = BTreeSet::from(["A"]);
        let other_purpose = MaintenanceRequest {
            request_purpose: "OTHER",
            ..request(&refs)
        };
        assert_eq!(
            validate_confirmed_removal_request(&other_purpose, Some(&confirmation(&refs)), |_| {
                true
            }),
            Err(UnconfirmedReason::OtherPurpose)
        );
    }

    #[test]
    fn replacing_or_expanding_the_original_scope_does_not_confirm() {
        let confirmed = BTreeSet::from(["A"]);
        for requested in [BTreeSet::from(["B"]), BTreeSet::from(["A", "B"])] {
            assert_eq!(
                validate_confirmed_removal_request(
                    &request(&requested),
                    Some(&confirmation(&confirmed)),
                    |_| true,
                ),
                Err(UnconfirmedReason::ScopeMismatch)
            );
        }
    }

    #[test]
    fn aliases_for_one_target_do_not_make_original_references_equal() {
        let requested = BTreeSet::from(["alias:A"]);
        let confirmed = BTreeSet::from(["canonical:A"]);
        let resolve_target = |reference| match reference {
            "alias:A" | "canonical:A" => Some("A"),
            _ => None,
        };
        assert_eq!(resolve_target("alias:A"), resolve_target("canonical:A"));
        assert_eq!(
            validate_confirmed_removal_request(
                &request(&requested),
                Some(&confirmation(&confirmed)),
                |reference| resolve_target(reference).is_some(),
            ),
            Err(UnconfirmedReason::ScopeMismatch)
        );
    }

    #[test]
    fn matching_original_sets_leave_unresolved_references_unconfirmed() {
        let refs = BTreeSet::from(["A", "unknown"]);
        assert_eq!(
            validate_confirmed_removal_request(
                &request(&refs),
                Some(&confirmation(&refs)),
                |reference| *reference == "A",
            ),
            Err(UnconfirmedReason::UnresolvedReference)
        );
    }

    #[test]
    fn two_empty_sets_leave_the_request_unconfirmed() {
        let refs = BTreeSet::new();
        assert_eq!(
            validate_confirmed_removal_request(&request(&refs), Some(&confirmation(&refs)), |_| {
                true
            }),
            Err(UnconfirmedReason::EmptyScope)
        );
    }
}
