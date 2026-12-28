use serde::de::DeserializeOwned;
use http::{HeaderMap, StatusCode};
use http_body_util::BodyExt;

/// A response with its body already read, ready to assert on.
///
/// Build one from what [`TestServer::call`](crate::TestServer::call)
/// returns with [`from_toxi_response`](TestResponse::from_toxi_response).
/// The status, headers and body can then be read as often as you like.
///
/// ```rust
/// use toxi_core::StatusCode;
/// use toxi_testing::TestResponse;
///
/// # #[tokio::main]
/// # async fn main() {
/// let raw = toxi_core::ToxiResponse::json(serde_json::json!({ "ok": true }));
/// let response = TestResponse::from_toxi_response(raw).await;
///
/// response.assert_status(StatusCode::OK);
/// assert_eq!(response.text().unwrap(), r#"{"ok":true}"#);
///
/// let parsed: serde_json::Value = response.json().unwrap();
/// assert_eq!(parsed["ok"], true);
/// assert_eq!(response.header("content-type"), Some("application/json"));
/// # }
/// ```
pub struct TestResponse {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl TestResponse {
    /// Build one from parts, without a server in the way.
    ///
    /// ```rust
    /// use toxi_core::StatusCode;
    /// use toxi_testing::TestResponse;
    ///
    /// let response = TestResponse::new(StatusCode::CREATED, b"made".to_vec());
    /// assert!(response.is_success());
    /// assert_eq!(response.body(), b"made");
    /// ```
    pub fn new(status: StatusCode, body: Vec<u8>) -> Self {
        Self {
            status,
            headers: HeaderMap::new(),
            body,
        }
    }

    /// Replace the headers. Mostly for building one by hand.
    ///
    /// ```rust
    /// use toxi_core::StatusCode;
    /// use toxi_testing::TestResponse;
    ///
    /// let mut headers = http::HeaderMap::new();
    /// headers.insert("x-request-id", "abc".parse().unwrap());
    /// let response = TestResponse::new(StatusCode::OK, Vec::new()).with_headers(headers);
    /// assert_eq!(response.header("x-request-id"), Some("abc"));
    /// ```
    pub fn with_headers(mut self, headers: HeaderMap) -> Self {
        self.headers = headers;
        self
    }

    /// All response headers.
    pub fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    /// The first value of a header, as text.
    ///
    /// Names are case insensitive. `None` if the header is missing or its
    /// value is not visible ASCII; use [`headers`](TestResponse::headers)
    /// for raw bytes or repeated headers.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }

    /// Assert a header has this value.
    pub fn assert_header(&self, name: &str, expected: &str) {
        assert_eq!(
            self.header(name),
            Some(expected),
            "expected header {name}: {expected}"
        );
    }

    /// Get status code
    pub fn status(&self) -> StatusCode {
        self.status
    }

    /// Get body as bytes
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// The body as a `String`, or the UTF-8 error that stopped it.
    ///
    /// Clones the bytes. For a body that may not be UTF-8, use
    /// [`text_lossy`](TestResponse::text_lossy).
    pub fn text(&self) -> Result<String, std::string::FromUtf8Error> {
        String::from_utf8(self.body.clone())
    }

    /// Get body as a lossy UTF-8 string.
    pub fn text_lossy(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }

    /// Parse the body as JSON. Does not check `content-type`.
    pub fn json<T: DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        serde_json::from_slice(&self.body)
    }

    /// Check if response is successful (2xx)
    pub fn is_success(&self) -> bool {
        self.status.is_success()
    }

    /// Assert response status code.
    pub fn assert_status(&self, expected: StatusCode) {
        assert_eq!(
            self.status, expected,
            "expected status {}, got {}",
            expected, self.status
        );
    }

    /// Assert response status is successful (2xx).
    pub fn assert_success(&self) {
        assert!(
            self.is_success(),
            "expected successful status, got {}",
            self.status
        );
    }

    /// Read a `ToxiResponse` body, keeping its status and headers.
    ///
    /// # Panics
    ///
    /// If the body fails to collect. A body that errors mid stream is a
    /// fault in the handler, and a panic in a test names the line.
    pub async fn from_toxi_response(response: toxi_core::ToxiResponse) -> Self {
        let (parts, body) = response.into_inner().into_parts();
        let bytes = body
            .collect()
            .await
            .expect("failed to collect response body")
            .to_bytes();
        Self::new(parts.status, bytes.to_vec()).with_headers(parts.headers)
    }
}

#[cfg(test)]
mod tests {
    use super::TestResponse;
    use http::StatusCode;

    #[test]
    fn text_lossy_handles_binary() {
        let response = TestResponse::new(StatusCode::OK, vec![0xff, 0xfe, b'A']);
        let text = response.text_lossy();
        assert!(text.contains('A'));
    }

    #[tokio::test]
    async fn from_toxi_response_collects_body() {
        let response = toxi_core::ToxiResponse::text("hello");
        let test_response = TestResponse::from_toxi_response(response).await;
        assert_eq!(test_response.status(), StatusCode::OK);
        assert_eq!(test_response.text().expect("text"), "hello");
    }

    #[tokio::test]
    async fn from_toxi_response_keeps_headers() {
        let mut response = toxi_core::ToxiResponse::text("hello");
        response.headers_mut().insert("X-Trace", "t1".parse().unwrap());
        let test_response = TestResponse::from_toxi_response(response).await;
        assert_eq!(test_response.header("x-trace"), Some("t1"));
        test_response.assert_header("X-TRACE", "t1");
        assert_eq!(test_response.header("missing"), None);
    }
}
