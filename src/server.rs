use toxi_core::{Router, ToxiRequest, ToxiResponse, Result};
use bytes::Bytes;
use http_body_util::Full;
use tower::Service;

/// Calls a tower service in process, with no socket in the way.
///
/// Wraps anything that is a `Service<ToxiRequest>` and `Clone` whose
/// response is a [`ToxiResponse`] or an `http::Response<B>`: a [`Router`],
/// or a router under toxi, tower or tower-http layers. [`test_router`] is the shorthand for the bare router case.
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
    S: Service<ToxiRequest> + Clone + Send + 'static,
    S::Response: toxi_core::service::IntoServiceResponse,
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
    /// into a response body. A Toxi [`Error`] comes back as itself, so
    /// `err.status_code()` is the status the handler meant and a 404 can be
    /// asserted on. A service with an error type of its own is wrapped in
    /// `Error::InternalServerError` carrying its Debug text.
    ///
    /// [`Error`]: toxi_core::Error
    pub async fn call(&mut self, request: ToxiRequest) -> Result<ToxiResponse> {
        use tower::ServiceExt;
        let service = self
            .service
            .ready()
            .await
            .map_err(|e| wrap("Service not ready", e))?;
        service
            .call(request)
            .await
            .map(toxi_core::service::IntoServiceResponse::into_service_response)
            .map_err(|e| wrap("Request failed", e))
    }

    /// Send a plain HTTP test request, converting its body to Toxi's.
    pub async fn call_http(&mut self, request: http::Request<Full<Bytes>>) -> Result<ToxiResponse> {
        let (parts, body) = request.into_parts();
        let body = toxi_core::types::Body::new(body);
        let request = http::Request::from_parts(parts, body);
        self.call(request).await
    }
}

/// Keep a Toxi error as itself; describe anything else.
///
/// The service bound is `Into<Box<dyn Error>>`, so the concrete type is
/// gone by the time we see it. Boxing and downcasting is how the original
/// variant, and its status, survive the trip.
fn wrap<E>(context: &str, err: E) -> toxi_core::Error
where
    E: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    let boxed: Box<dyn std::error::Error + Send + Sync> = err.into();
    match boxed.downcast::<toxi_core::Error>() {
        Ok(error) => *error,
        Err(other) => toxi_core::Error::InternalServerError(format!("{context}: {other:?}")),
    }
}

/// Helper to test a router
pub fn test_router(router: Router) -> TestServer<Router> {
    TestServer::new(router)
}

#[cfg(test)]
mod error_passthrough {
    use super::*;
    use toxi_core::{Error, Request, Response, StatusCode};

    async fn missing(_req: Request) -> Result<Response> {
        Err(Error::NotFound("widget".into()))
    }

    #[tokio::test]
    async fn a_handler_error_keeps_its_status() {
        let mut router = Router::new();
        router.get("/widget", missing);
        let mut server = test_router(router);

        let Err(err) = server.call(crate::TestRequest::get("/widget").build_toxi()).await
        else {
            panic!("the handler returned Err; the harness did not");
        };

        assert_eq!(err.status_code(), StatusCode::NOT_FOUND);
        assert!(matches!(err, Error::NotFound(_)), "{err:?}");
    }

    #[tokio::test]
    async fn an_unrouted_path_keeps_its_status() {
        let router = Router::new();
        let mut server = test_router(router);

        let Err(err) = server.call(crate::TestRequest::get("/nowhere").build_toxi()).await
        else {
            panic!("no route matches, so this is not an Ok");
        };

        assert_eq!(err.status_code(), StatusCode::NOT_FOUND);
    }
}
