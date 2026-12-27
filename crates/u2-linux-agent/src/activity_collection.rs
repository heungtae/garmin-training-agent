//! Garmin Personal API read-only collection boundary. No persistence or scheduling.

use std::collections::HashSet;
use std::io::Read;
use std::time::{Duration, Instant};

use reqwest::blocking::Client;
use reqwest::header::{ACCEPT, AUTHORIZATION, HeaderValue};
use serde_json::Value;

const ORIGIN: &str = "https://personal.connectapi.garmin.com";
const TOKEN_PATH: &str = "/personalapitoken-service/personal-api/personal-api-key/token";
const LIST_PATH: &str = "/activitylist-service/activities/search/activities";
const DETAIL_PATH: &str = "/activity-service/activity/";
const MAX_TOTAL_RESPONSE_BYTES: usize = 33_554_432;

/// Local safety bounds, not Garmin rate limits or completeness guarantees.
#[derive(Clone, Copy)]
pub struct CollectionLimits {
    pub page_size: u32,
    pub max_pages: u32,
    pub max_response_bytes: usize,
    pub total_timeout: Duration,
}

impl Default for CollectionLimits {
    fn default() -> Self {
        Self {
            page_size: 50,
            max_pages: 20,
            max_response_bytes: 2_097_152,
            total_timeout: Duration::from_secs(60),
        }
    }
}

impl CollectionLimits {
    fn validate(self) -> Result<Self, CollectionError> {
        if !(1..=100).contains(&self.page_size)
            || !(1..=100).contains(&self.max_pages)
            || !(1024..=8_388_608).contains(&self.max_response_bytes)
            || self.total_timeout < Duration::from_secs(1)
            || self.total_timeout > Duration::from_secs(300)
        {
            return Err(CollectionError::InvalidLimits);
        }
        Ok(self)
    }
}

/// Errors intentionally contain neither response bodies nor request URLs or IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionError {
    MissingKey,
    InvalidLimits,
    Unauthorized,
    Forbidden,
    RateLimited,
    Server,
    UnexpectedStatus(u16),
    Network,
    Timeout,
    ResponseTooLarge,
    InvalidResponse,
    RepeatedActivity,
    PageLimit,
    /// An empty page was observed, but the API does not guarantee completeness.
    EndUnverified,
}

/// Records contain private raw Garmin values and intentionally do not implement Debug.
pub struct Activity {
    pub summary: Value,
    pub detail: Result<Value, CollectionError>,
}

/// An observed empty page is not proof that a changing remote dataset was complete.
/// `next_offset` is an observation only: when any error occurs callers must retry
/// the original batch rather than use it as a durable recovery cursor.
pub struct CollectionResult {
    pub activities: Vec<Activity>,
    pub pages_read: u32,
    pub next_offset: u32,
    pub empty_page_observed: bool,
    pub incomplete_reason: Option<CollectionError>,
}

struct Response {
    status: u16,
    body: Vec<u8>,
}

trait Transport {
    fn send(
        &self,
        post: bool,
        path: &str,
        authorization: &str,
        timeout: Duration,
        max_bytes: usize,
    ) -> Result<Response, CollectionError>;
}

struct HttpTransport(Client);

impl HttpTransport {
    fn new() -> Result<Self, CollectionError> {
        Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map(Self)
            .map_err(|_| CollectionError::Network)
    }
}

impl Transport for HttpTransport {
    fn send(
        &self,
        post: bool,
        path: &str,
        authorization: &str,
        timeout: Duration,
        max_bytes: usize,
    ) -> Result<Response, CollectionError> {
        let mut header =
            HeaderValue::from_str(authorization).map_err(|_| CollectionError::InvalidResponse)?;
        header.set_sensitive(true);
        let url = format!("{ORIGIN}{path}");
        let request = if post {
            self.0.post(url)
        } else {
            self.0.get(url)
        };
        let mut response = request
            .header(AUTHORIZATION, header)
            .header(ACCEPT, "*/*")
            .timeout(timeout)
            .send()
            .map_err(|e| {
                if e.is_timeout() {
                    CollectionError::Timeout
                } else {
                    CollectionError::Network
                }
            })?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Ok(Response {
                status,
                body: Vec::new(),
            });
        }
        let mut body = Vec::new();
        response
            .by_ref()
            .take((max_bytes + 1) as u64)
            .read_to_end(&mut body)
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::TimedOut {
                    CollectionError::Timeout
                } else {
                    CollectionError::Network
                }
            })?;
        if body.len() > max_bytes {
            return Err(CollectionError::ResponseTooLarge);
        }
        Ok(Response { status, body })
    }
}

fn status(response: Response) -> Result<Vec<u8>, CollectionError> {
    match response.status {
        200..=299 => Ok(response.body),
        401 => Err(CollectionError::Unauthorized),
        403 => Err(CollectionError::Forbidden),
        429 => Err(CollectionError::RateLimited),
        500..=599 => Err(CollectionError::Server),
        n => Err(CollectionError::UnexpectedStatus(n)),
    }
}

fn remaining(start: Instant, limits: CollectionLimits) -> Result<Duration, CollectionError> {
    limits
        .total_timeout
        .checked_sub(start.elapsed())
        .filter(|d| !d.is_zero())
        .ok_or(CollectionError::Timeout)
}

fn call<T: Transport>(
    transport: &T,
    post: bool,
    path: &str,
    auth: &str,
    start: Instant,
    limits: CollectionLimits,
    budget: &mut usize,
) -> Result<Vec<u8>, CollectionError> {
    if *budget == 0 {
        return Err(CollectionError::ResponseTooLarge);
    }
    let bytes = status(transport.send(
        post,
        path,
        auth,
        remaining(start, limits)?,
        limits.max_response_bytes.min(*budget),
    )?)?;
    *budget = budget.saturating_sub(bytes.len());
    Ok(bytes)
}

/// Read a bounded batch starting at `start_offset`. Secrets and data remain in memory.
pub fn collect(
    api_key: &str,
    start_offset: u32,
    limits: CollectionLimits,
) -> Result<CollectionResult, CollectionError> {
    let transport = HttpTransport::new()?;
    collect_with(&transport, api_key, start_offset, limits)
}

fn activity_id(value: &Value) -> Result<String, CollectionError> {
    let v = value
        .get("activityId")
        .ok_or(CollectionError::InvalidResponse)?;
    let s = match v {
        Value::String(s) => s.clone(),
        Value::Number(n) if n.is_u64() => n.to_string(),
        _ => return Err(CollectionError::InvalidResponse),
    };
    if s.is_empty() {
        return Err(CollectionError::InvalidResponse);
    }
    Ok(s)
}

/// Encode a single opaque ID as one URL segment, without normalizing its bytes.
fn activity_detail_path(id: &str) -> Result<String, CollectionError> {
    // URL parsers normalize literal and percent-encoded dot segments. Refuse
    // these exact IDs rather than accidentally sending a different path.
    if id == "." || id == ".." {
        return Err(CollectionError::InvalidResponse);
    }
    let mut path = String::from(DETAIL_PATH);
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for byte in id.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            path.push(char::from(byte));
        } else {
            path.push('%');
            path.push(char::from(HEX[(byte >> 4) as usize]));
            path.push(char::from(HEX[(byte & 15) as usize]));
        }
    }
    Ok(path)
}

fn collect_with<T: Transport>(
    transport: &T,
    api_key: &str,
    start_offset: u32,
    limits: CollectionLimits,
) -> Result<CollectionResult, CollectionError> {
    if api_key.trim().is_empty() {
        return Err(CollectionError::MissingKey);
    }
    let limits = limits.validate()?;
    let started = Instant::now();
    let mut budget = MAX_TOTAL_RESPONSE_BYTES;
    let token_bytes = call(
        transport,
        true,
        TOKEN_PATH,
        &format!("ApiKey {api_key}"),
        started,
        limits,
        &mut budget,
    )?;
    let token = std::str::from_utf8(&token_bytes)
        .map_err(|_| CollectionError::InvalidResponse)?
        .trim();
    if token.is_empty() || token.bytes().any(|b| b.is_ascii_control()) {
        return Err(CollectionError::InvalidResponse);
    }
    let auth = format!("Bearer {token}");
    let mut result = CollectionResult {
        activities: Vec::new(),
        pages_read: 0,
        next_offset: start_offset,
        empty_page_observed: false,
        incomplete_reason: None,
    };
    let mut seen = HashSet::new();
    for _ in 0..limits.max_pages {
        let path = format!(
            "{LIST_PATH}?start={}&limit={}",
            result.next_offset, limits.page_size
        );
        let page = match call(transport, false, &path, &auth, started, limits, &mut budget)
            .and_then(|b| {
                serde_json::from_slice::<Vec<Value>>(&b)
                    .map_err(|_| CollectionError::InvalidResponse)
            }) {
            Ok(page) => page,
            Err(e) => {
                result.incomplete_reason = Some(e);
                return Ok(result);
            }
        };
        result.pages_read += 1;
        if page.is_empty() {
            result.empty_page_observed = true;
            result
                .incomplete_reason
                .get_or_insert(CollectionError::EndUnverified);
            return Ok(result);
        }
        if page.len() > limits.page_size as usize {
            result.incomplete_reason = Some(CollectionError::InvalidResponse);
            return Ok(result);
        }
        for summary in &page {
            let id = match activity_id(summary) {
                Ok(id) => id,
                Err(e) => {
                    result.incomplete_reason = Some(e);
                    return Ok(result);
                }
            };
            if !seen.insert(id.clone()) {
                result.incomplete_reason = Some(CollectionError::RepeatedActivity);
                return Ok(result);
            }
            let path = match activity_detail_path(&id) {
                Ok(path) => path,
                Err(error) => {
                    result.incomplete_reason = Some(error);
                    return Ok(result);
                }
            };
            let detail = call(transport, false, &path, &auth, started, limits, &mut budget)
                .and_then(|b| {
                    let value: Value =
                        serde_json::from_slice(&b).map_err(|_| CollectionError::InvalidResponse)?;
                    if !value.is_object() {
                        return Err(CollectionError::InvalidResponse);
                    }
                    if activity_id(&value)? != id {
                        return Err(CollectionError::InvalidResponse);
                    }
                    Ok(value)
                });
            if let Err(error) = detail {
                result.incomplete_reason.get_or_insert(error);
            }
            let stop = matches!(
                detail,
                Err(CollectionError::RateLimited
                    | CollectionError::Unauthorized
                    | CollectionError::Forbidden
                    | CollectionError::Timeout
                    | CollectionError::Network
                    | CollectionError::ResponseTooLarge)
            );
            result.activities.push(Activity {
                summary: summary.clone(),
                detail,
            });
            if stop {
                return Ok(result);
            }
        }
        result.next_offset = match result.next_offset.checked_add(page.len() as u32) {
            Some(n) => n,
            None => {
                result.incomplete_reason = Some(CollectionError::InvalidResponse);
                return Ok(result);
            }
        };
    }
    result
        .incomplete_reason
        .get_or_insert(CollectionError::PageLimit);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;

    struct Fake {
        responses: RefCell<VecDeque<Result<Response, CollectionError>>>,
        requests: RefCell<Vec<(bool, String, String)>>,
    }
    impl Fake {
        fn new(items: Vec<Result<Response, CollectionError>>) -> Self {
            Self {
                responses: RefCell::new(items.into()),
                requests: RefCell::new(Vec::new()),
            }
        }
    }
    impl Transport for Fake {
        fn send(
            &self,
            post: bool,
            path: &str,
            authorization: &str,
            _timeout: Duration,
            max_bytes: usize,
        ) -> Result<Response, CollectionError> {
            self.requests
                .borrow_mut()
                .push((post, path.to_owned(), authorization.to_owned()));
            let response = self
                .responses
                .borrow_mut()
                .pop_front()
                .expect("unexpected request")?;
            if response.body.len() > max_bytes {
                return Err(CollectionError::ResponseTooLarge);
            }
            Ok(response)
        }
    }
    fn response(status: u16, body: &str) -> Result<Response, CollectionError> {
        Ok(Response {
            status,
            body: body.as_bytes().to_vec(),
        })
    }
    fn limits() -> CollectionLimits {
        CollectionLimits {
            page_size: 1,
            max_pages: 3,
            max_response_bytes: 1024,
            total_timeout: Duration::from_secs(3),
        }
    }

    #[test]
    fn authenticates_reads_pages_and_details_without_claiming_completeness() {
        let fake = Fake::new(vec![
            response(200, "synthetic-token"),
            response(200, r#"[{"activityId":"001"}]"#),
            response(200, r#"{"activityId":"001"}"#),
            response(200, "[]"),
        ]);
        let out =
            collect_with(&fake, "synthetic-key", 0, limits()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(out.activities.len(), 1);
        assert!(out.activities[0].detail.is_ok());
        assert_eq!(out.pages_read, 2);
        assert_eq!(out.next_offset, 1);
        assert!(out.empty_page_observed);
        assert_eq!(out.incomplete_reason, Some(CollectionError::EndUnverified));
        let requests = fake.requests.borrow();
        assert_eq!(
            requests[0],
            (true, TOKEN_PATH.into(), "ApiKey synthetic-key".into())
        );
        assert_eq!(requests[1].1, format!("{LIST_PATH}?start=0&limit=1"));
        assert_eq!(requests[2].1, format!("{DETAIL_PATH}001"));
        assert_eq!(requests[3].2, "Bearer synthetic-token");
    }

    #[test]
    fn authentication_rejection_is_not_empty_data() {
        let fake = Fake::new(vec![response(401, "secret response")]);
        assert!(matches!(
            collect_with(&fake, "synthetic-key", 0, limits()),
            Err(CollectionError::Unauthorized)
        ));
    }

    #[test]
    fn missing_key_and_invalid_limits_are_rejected_before_request() {
        let fake = Fake::new(vec![]);
        assert!(matches!(
            collect_with(&fake, "", 0, limits()),
            Err(CollectionError::MissingKey)
        ));
        let mut invalid = limits();
        invalid.max_pages = 0;
        assert!(matches!(
            collect_with(&fake, "key", 0, invalid),
            Err(CollectionError::InvalidLimits)
        ));
        assert!(fake.requests.borrow().is_empty());
    }

    #[test]
    fn list_failure_preserves_incomplete_state_and_never_looks_empty() {
        let fake = Fake::new(vec![response(200, "token"), response(429, "not recorded")]);
        let out = collect_with(&fake, "key", 0, limits()).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(!out.empty_page_observed);
        assert_eq!(out.incomplete_reason, Some(CollectionError::RateLimited));
    }

    #[test]
    fn detail_failure_preserves_summary_and_marks_incomplete() {
        let fake = Fake::new(vec![
            response(200, "token"),
            response(200, r#"[{"activityId":7}]"#),
            response(500, "sensitive"),
            response(200, "[]"),
        ]);
        let out = collect_with(&fake, "key", 0, limits()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(out.activities.len(), 1);
        assert!(matches!(
            out.activities[0].detail,
            Err(CollectionError::Server)
        ));
        assert_eq!(out.incomplete_reason, Some(CollectionError::Server));
        assert!(out.empty_page_observed);
    }

    #[test]
    fn repeated_id_stops_without_duplicate_detail() {
        let fake = Fake::new(vec![
            response(200, "token"),
            response(200, r#"[{"activityId":7}]"#),
            response(200, r#"{"activityId":7}"#),
            response(200, r#"[{"activityId":7}]"#),
        ]);
        let out = collect_with(&fake, "key", 0, limits()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(out.activities.len(), 1);
        assert_eq!(
            out.incomplete_reason,
            Some(CollectionError::RepeatedActivity)
        );
    }

    #[test]
    fn page_limit_retains_progress_but_never_claims_empty_page() {
        let mut bounds = limits();
        bounds.max_pages = 1;
        let fake = Fake::new(vec![
            response(200, "token"),
            response(200, r#"[{"activityId":7}]"#),
            response(200, r#"{"activityId":7}"#),
        ]);
        let out = collect_with(&fake, "key", 0, bounds).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(out.next_offset, 1);
        assert_eq!(out.incomplete_reason, Some(CollectionError::PageLimit));
        assert!(!out.empty_page_observed);
    }

    #[test]
    fn response_and_time_limits_are_distinguished() {
        let fake = Fake::new(vec![
            response(200, "token"),
            Err(CollectionError::ResponseTooLarge),
        ]);
        let out = collect_with(&fake, "key", 0, limits()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(
            out.incomplete_reason,
            Some(CollectionError::ResponseTooLarge)
        );
        let fake = Fake::new(vec![Err(CollectionError::Timeout)]);
        assert!(matches!(
            collect_with(&fake, "key", 0, limits()),
            Err(CollectionError::Timeout)
        ));
    }

    #[test]
    fn invalid_ids_and_invalid_json_do_not_leak_data() {
        let fake = Fake::new(vec![
            response(200, "token"),
            response(200, r#"[{"activityId":""}]"#),
        ]);
        let out = collect_with(&fake, "key", 0, limits()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(
            out.incomplete_reason,
            Some(CollectionError::InvalidResponse)
        );
        assert!(!format!("{:?}", out.incomplete_reason).contains("private"));
        let fake = Fake::new(vec![response(200, "token"), response(200, "not-json")]);
        let out = collect_with(&fake, "key", 0, limits()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(
            out.incomplete_reason,
            Some(CollectionError::InvalidResponse)
        );
    }

    #[test]
    fn opaque_ids_preserve_case_zeroes_and_encode_a_single_path_segment() {
        let examples = [
            ("AbC-000", "AbC-000"),
            ("000", "000"),
            ("../private?x#%", "..%2Fprivate%3Fx%23%25"),
            ("한글", "%ED%95%9C%EA%B8%80"),
            ("a\\b", "a%5Cb"),
        ];
        for (id, encoded) in examples {
            let value = serde_json::json!({"activityId": id});
            assert_eq!(activity_id(&value).unwrap(), id);
            let path = activity_detail_path(id).unwrap();
            assert_eq!(path, format!("{DETAIL_PATH}{encoded}"));
            let url = reqwest::Url::parse(&format!("{ORIGIN}{path}")).unwrap();
            assert_eq!(url.path(), path);
            assert!(url.query().is_none());
            assert!(url.fragment().is_none());
        }
        let long_id = "x".repeat(64);
        assert_eq!(
            activity_id(&serde_json::json!({"activityId": long_id}))
                .unwrap()
                .len(),
            64
        );
        assert!(activity_detail_path(".").is_err());
        assert!(activity_detail_path("..").is_err());
    }

    #[test]
    fn unsafe_dot_segment_is_rejected_without_sending_detail_request() {
        let fake = Fake::new(vec![
            response(200, "token"),
            response(200, r#"[{"activityId":".."}]"#),
        ]);
        let out = collect_with(&fake, "key", 0, limits()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(
            out.incomplete_reason,
            Some(CollectionError::InvalidResponse)
        );
        assert_eq!(fake.requests.borrow().len(), 2);
    }

    #[test]
    fn encoded_opaque_identifier_is_used_for_detail_and_preserved() {
        let fake = Fake::new(vec![
            response(200, "token"),
            response(200, r#"[{"activityId":"Ab/001?x"}]"#),
            response(200, r#"{"activityId":"Ab/001?x"}"#),
            response(200, "[]"),
        ]);
        let out = collect_with(&fake, "key", 0, limits()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(out.activities[0].summary["activityId"], "Ab/001?x");
        assert!(out.activities[0].detail.is_ok());
        assert_eq!(out.incomplete_reason, Some(CollectionError::EndUnverified));
        assert_eq!(
            fake.requests.borrow()[2].1,
            format!("{DETAIL_PATH}Ab%2F001%3Fx")
        );
    }

    #[test]
    fn checked_offset_overflow_stops_the_run() {
        let fake = Fake::new(vec![
            response(200, "token"),
            response(200, r#"[{"activityId":7}]"#),
            response(200, r#"{"activityId":7}"#),
        ]);
        let out =
            collect_with(&fake, "key", u32::MAX, limits()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(
            out.incomplete_reason,
            Some(CollectionError::InvalidResponse)
        );
    }

    #[test]
    fn total_byte_budget_and_elapsed_deadline_fail_closed() {
        let fake = Fake::new(vec![response(200, "abc"), response(200, "def")]);
        let mut budget = 5;
        assert_eq!(
            call(
                &fake,
                false,
                "/test",
                "Bearer test",
                Instant::now(),
                limits(),
                &mut budget
            )
            .unwrap(),
            b"abc"
        );
        assert_eq!(budget, 2);
        assert!(matches!(
            call(
                &fake,
                false,
                "/test",
                "Bearer test",
                Instant::now(),
                limits(),
                &mut budget
            ),
            Err(CollectionError::ResponseTooLarge)
        ));
        assert_eq!(
            remaining(Instant::now() - Duration::from_secs(4), limits()),
            Err(CollectionError::Timeout)
        );
    }

    #[test]
    fn rate_limited_detail_stops_immediately_and_keeps_summary() {
        let fake = Fake::new(vec![
            response(200, "token"),
            response(200, r#"[{"activityId":7}]"#),
            response(429, ""),
        ]);
        let out = collect_with(&fake, "key", 0, limits()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(out.activities.len(), 1);
        assert_eq!(out.incomplete_reason, Some(CollectionError::RateLimited));
        assert_eq!(fake.requests.borrow().len(), 3);
    }
}
