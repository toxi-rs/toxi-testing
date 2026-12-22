use toxi_core::{Router, ToxiRequest, ToxiResponse, Result};
use bytes::Bytes;
use http_body_util::Full;
use tower::Service;

/// Calls a tower service in process, with no socket in the way.
///
/// Wraps anything that is a `Service<ToxiRequest, Response = ToxiResponse>`
/// and `Clone`, which a [`Router`] is and a middleware stack over one also
/// is. [`test_router`] is the shorthand for the bare router case.
///
/// This server is **single-threaded by design**: it holds a single `&mut` reference
/// to the underlying service and processes one request at a time.  For concurrent
/// tests, create a separate `TestServer` per test function (the server is cheap to
/// construct), or clone this one.
///
/// # Example
///
/// ```rust
/// use toxi_core::{Request, Response, Result, Router, StatusCode};
/// use toxi_testing::{test_router, TestRequest};
///
/// async fn hello(_req: Request) -> Result<Response> {
///     Ok(Response::text("hello"))
/// }
///
/// # #[tokio::main]
/// # async fn main() {
/// let mut router = Router::new();
/// router.get("/hello", hello);
///
/// let mut server = test_router(router);
/// let resp = server
///     .call(TestRequest::get("/hello").build_toxi())
///     .await
///     .expect("handler returned Ok");
/// assert_eq!(resp.status(), StatusCode::OK);
/// # }
/// ```
pub struct TestServer<S> {
    service: S,
}

impl<S> Clone for TestServer<S>
where
    S: Clone,
{
    fn clone(&self) -> Self {
        Self {
            service: self.service.clone(),
        }
    }
}

impl<S> TestServer<S>
where
    S: Service<ToxiRequest, Response = ToxiResponse> + Clone + Send + 'static,
    S::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    S::Future: Send,
{
    /// Create a new test server from a service
    pub fn new(service: S) -> Self {
        Self { service }
    }

    /// Send a request to the test server.
    ///
    /// Because the underlying Tower `Service` requires `&mut self` for `ready()`,
    /// this method takes `&mut self`.  If you need concurrent requests, either
    /// clone the test server or construct a fresh one per concurrent task.
    ///
    /// A handler that returns `Err`, and a path the router does not match,
    /// both come back here as `Err`: nothing in this crate renders an error
    /// into a response body. The error is wrapped in
    /// `Error::InternalServerError` with the original variant in its
    /// message, so `status_code()` on it reads 500 whatever the handler
    /// said. Assert on the message.
    pub async fn call(&mut self, request: ToxiRequest) -> Result<ToxiResponse> {
        use tower::ServiceExt;
        self.service
            .ready()
            .await
            .map_err(|e| toxi_core::Error::InternalServerError(format!("Service not ready: {:?}", e.into())))?
            .call(request)
            .await
            .map_err(|e| toxi_core::Error::InternalServerError(format!("Request failed: {:?}", e.into())))
    }

    /// Send a plain HTTP test request, converting its body to Toxi's.
    pub async fn call_http(&mut self, request: http::Request<Full<Bytes>>) -> Result<ToxiResponse> {
        let (parts, body) = request.into_parts();
        let body = toxi_core::types::Body::new(body);
        let request = http::Request::from_parts(parts, body);
        self.call(request).await
    }
}

/// Helper to test a router
pub fn test_router(router: Router) -> TestServer<Router> {
    TestServer::new(router)
}
