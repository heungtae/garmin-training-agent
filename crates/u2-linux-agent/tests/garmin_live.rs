//! Opt-in read-only smoke test. It never prints Garmin response bodies or identifiers.
use garmin_training_agent::activity_collection::{CollectionLimits, collect};
use std::time::Duration;

#[test]
#[ignore = "requires an authorized Garmin Personal API key and network access"]
fn live_personal_api_collection() {
    let key = std::env::var("GARMIN_API_KEY").expect("GARMIN_API_KEY is not set");
    let limits = CollectionLimits {
        page_size: 1,
        max_pages: 1,
        max_response_bytes: 2_097_152,
        total_timeout: Duration::from_secs(30),
    };
    let result =
        collect(&key, 0, limits).unwrap_or_else(|error| panic!("collection failed: {error:?}"));
    assert!(result.pages_read == 1, "first page was not read");
    assert!(
        !result.activities.is_empty(),
        "no activity available for detail check"
    );
    assert!(result.activities[0].detail.is_ok(), "detail request failed");
}
