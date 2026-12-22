use serde::de::DeserializeOwned;
use http::StatusCode;
use http_body_util::BodyExt;

/// A response with its body already collected.
///
/// [`TestServer::call`](crate::TestServer::call) hands back a
/// `ToxiResponse`, whose body is a stream that can only be read once.
/// Passing it through [`from_toxi_response`](TestResponse::from_toxi_response)
/// collects that stream into a `Vec<u8>`, so the status, the bytes, the
/// text and the parsed JSON can all be read off the same value.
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
/// # }
/// ```
pub struct TestResponse {
    status: StatusCode,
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
        Self { status, body }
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

    /// Parse the body as JSON.
    ///
    /// Does not look at `content-type`: the status and the headers are not
    /// kept on this type, only the status code is.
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

    /// Collect a `ToxiResponse` body and keep its status.
    ///
    /// Headers are not carried over. Assert on those before converting,
    /// off the `ToxiResponse` itself.
    ///
    /// # Panics
    ///
    /// If the body fails to collect. A body that errors mid stream is a
    /// fault in the handler, and a panic in a test names the line.
    pub async fn from_toxi_response(response: toxi_core::ToxiResponse) -> Self {
        let response = response.into_inner();
        let status = response.status();
        let body = response.into_body();
        let bytes = body
            .collect()
            .await
            .expect("failed to collect response body")
            .to_bytes();
        Self::new(status, bytes.to_vec())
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
}
