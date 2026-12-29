# toxi-testing

Test a Toxi app without starting a server. Build a request, send it to your
router in process, and assert on the response. No port, no network, so each
test runs about as fast as a function call.

## Install

```toml
[dev-dependencies]
toxi-testing = "4"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Quick start

```rust
use toxi_core::{Request, Response, Result, Router, StatusCode};
use toxi_testing::{test_router, TestRequest, TestResponse};

async fn ping(_req: Request) -> Result<Response> {
    Ok(Response::text("pong"))
}

#[tokio::main]
async fn main() {
    let mut router = Router::new();
    router.get("/ping", ping);
    let mut server = test_router(router);

    let raw = server
        .call(TestRequest::get("/ping").build_toxi())
        .await
        .expect("handler returned Ok");
    let response = TestResponse::from_toxi_response(raw).await;

    response.assert_status(StatusCode::OK);
    assert_eq!(response.text().unwrap(), "pong");
}
```

In a test file, put the router in a helper and write each test with
`#[tokio::test]`:

```rust
# use toxi_core::{Request, Response, Result, Router};
# use toxi_testing::{test_router, TestRequest, TestResponse, TestServer};
# async fn health(_req: Request) -> Result<Response> { Ok(Response::text("ok")) }
fn app() -> TestServer<Router> {
    let mut router = Router::new();
    router.get("/health", health);
    test_router(router)
}

#[tokio::test]
async fn health_is_ok() {
    let mut server = app();
    let raw = server.call(TestRequest::get("/health").build_toxi()).await.unwrap();
    let response = TestResponse::from_toxi_response(raw).await;

    response.assert_success();
    assert_eq!(response.text().unwrap(), "ok");
}
# fn main() {}
```

## Send JSON and read JSON back

```rust
use toxi_core::{BodyExt, Request, Response, Result, Router, StatusCode};
use toxi_testing::{test_router, TestRequest, TestResponse};

async fn create_user(req: Request) -> Result<Response> {
    let bytes = req.into_body().collect().await.expect("body").to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes)?;
    Ok(Response::json(serde_json::json!({ "id": 1, "name": body["name"] })))
}

# #[tokio::main] async fn main() {
let mut router = Router::new();
router.post("/users", create_user);
let mut server = test_router(router);

let request = TestRequest::post("/users")
    .header("x-api-key", "test")
    .json(&serde_json::json!({ "name": "ada" }))
    .build_toxi();

let raw = server.call(request).await.unwrap();
let response = TestResponse::from_toxi_response(raw).await;

response.assert_status(StatusCode::OK);
let body: serde_json::Value = response.json().unwrap();
assert_eq!(body["name"], "ada");
# }
```

`TestRequest` has `get`, `post`, `put` and `delete`, plus
`new(Method, uri)` for any other method. `.json` also sets
`content-type: application/json`.

## Assert on errors and 404s

A handler that returns `Err`, and a path with no route, come back as `Err`
from `call`, not as a response with an error status. Check the error's
status or variant:

```rust
use toxi_core::{Error, Request, Response, Result, Router, StatusCode};
use toxi_testing::{test_router, TestRequest};

async fn rejects(_req: Request) -> Result<Response> {
    Err(Error::BadRequest("name is required".into()))
}

# #[tokio::main] async fn main() {
let mut router = Router::new();
router.post("/users", rejects);
let mut server = test_router(router);

let err = server
    .call(TestRequest::post("/users").build_toxi())
    .await
    .unwrap_err();
assert!(matches!(err, Error::BadRequest(_)));
assert_eq!(err.status_code(), StatusCode::BAD_REQUEST);

let err = server
    .call(TestRequest::get("/nope").build_toxi())
    .await
    .err()
    .expect("no such route");
assert_eq!(err.status_code(), StatusCode::NOT_FOUND);
# }
```

`unwrap_err` works here, and so does `.err().expect(..)` when you want the
failure to say what you expected.

## Test a middleware stack

`TestServer::new` takes any tower service over Toxi's request whose
response is a `Response` or an `http::Response`, so you can test your
router with its toxi, tower or tower-http layers on:

```rust
use toxi_core::service::HttpResponse;
use toxi_core::{Request, Response, Result, Router};
use toxi_testing::{TestRequest, TestResponse, TestServer};
use tower::ServiceExt;

async fn hello(_req: Request) -> Result<Response> {
    Ok(Response::text("hi"))
}

# #[tokio::main] async fn main() {
let mut router = Router::new();
router.get("/", hello);

// Any layer works here; this one adds a header.
// A router answers http::Response<Body> as a tower service. It takes a
// request with any body, so name the request type for ServiceExt.
let stack = ServiceExt::<Request>::map_response(router, |mut res: HttpResponse| {
    res.headers_mut().insert("x-stack", "1".parse().unwrap());
    res
});

let mut server = TestServer::new(stack);
let raw = server.call(TestRequest::get("/").build_toxi()).await.unwrap();
let response = TestResponse::from_toxi_response(raw).await;

assert_eq!(response.header("x-stack"), Some("1"));
response.assert_header("content-type", "text/plain");
# }
```

`header(name)` returns the first value as text, ignoring case in the name.
`headers()` gives the full `HeaderMap`. Add `tower` (and any middleware
crate you use) to your own dev-dependencies.

## Feature flags

None.

## Limits

Requests are passed to your service directly, never over a socket. HTTP
parsing, TLS, HTTP/2 and keep-alive are not exercised; test those against a
real listener.

## More

- [docs/reference.md](https://github.com/toxi-rs/toxi-testing/blob/main/docs/reference.md): every method on `TestRequest`,
  `TestServer` and `TestResponse`, and the non panicking builders.

[Docs](https://rust-toxi.dev/docs/toxi-testing) ·
[Repo](https://github.com/toxi-rs/toxi-testing) ·
[Changelog](https://github.com/toxi-rs/toxi-testing/blob/main/CHANGELOG.md)
