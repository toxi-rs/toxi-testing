# toxi-testing

Build a request, call a router in process, assert on what comes back. No
socket, no port, no server task.

```toml
[dev-dependencies]
toxi-testing = "4"
```

Three types and one function:

| | |
|---|---|
| [`TestRequest`](#testrequest) | builds a request |
| [`TestServer`](#testserver) | calls a tower service with it |
| [`TestResponse`](#testresponse) | collects the body and asserts on it |
| [`test_router`](#testserver) | `TestServer::new` for a plain `Router` |

## A complete test

```rust
use toxi_core::{Request, Response, Result, Router, StatusCode};
use toxi_testing::{test_router, TestRequest, TestResponse};

async fn create_user(req: Request) -> Result<Response> {
    use toxi_core::BodyExt;
    let bytes = req.into_body().collect().await.expect("body").to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes)?;
    Ok(Response::json(serde_json::json!({
        "id": 1,
        "name": body["name"],
    })))
}

#[tokio::main]
async fn main() {
    // 1. the router under test, built exactly as the application builds it
    let mut router = Router::new();
    router.post("/users", create_user);

    // 2. a server around it
    let mut server = test_router(router);

    // 3. a request
    let request = TestRequest::post("/users")
        .header("x-api-key", "test")
        .json(&serde_json::json!({ "name": "ada" }))
        .build_toxi();

    // 4. the call, and the response collected for assertions
    let raw = server.call(request).await.expect("handler returned Ok");
    let response = TestResponse::from_toxi_response(raw).await;

    // 5. the assertions
    response.assert_status(StatusCode::OK);
    let body: serde_json::Value = response.json().expect("a JSON body");
    assert_eq!(body["name"], "ada");
    assert_eq!(body["id"], 1);
}
```

In a real test file steps 3 to 5 are the test and steps 1 and 2 are a
fixture. Written as a test it is:

```rust
# use toxi_core::{Request, Response, Result, Router, StatusCode};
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
    let raw = server
        .call(TestRequest::get("/health").build_toxi())
        .await
        .unwrap();
    let response = TestResponse::from_toxi_response(raw).await;

    response.assert_success();
    assert_eq!(response.text().unwrap(), "ok");
}
# fn main() {}
```

## TestRequest

A builder. Four constructors by method, plus `new` for anything else:

```rust
use toxi_core::Method;
use toxi_testing::TestRequest;

let _ = TestRequest::get("/users?page=2");
let _ = TestRequest::post("/users");
let _ = TestRequest::put("/users/1");
let _ = TestRequest::delete("/users/1");
let _ = TestRequest::new(Method::PATCH, "/users/1");
```

Then any of:

| Call | Effect |
|---|---|
| `.header(name, value)` | inserts a header, **replacing** one of the same name |
| `.json(&value)` | serializes to the body and sets `content-type: application/json` |
| `.body(bytes)` | sets the raw body and touches no headers |

and one of two terminators:

| Call | Returns | Use for |
|---|---|---|
| `.build_toxi()` | `ToxiRequest` | `TestServer::call`, and calling a tower service yourself |
| `.build()` | `http::Request<Full<Bytes>>` | `TestServer::call_http`, and anything that wants a plain http request |

`.header`, `.json` and `.build` **panic** on bad input: an invalid header
name, a value with a newline in it, a type whose `Serialize` fails, a URI
that will not parse. That is what you want in a test, where a panic names
the line. Where the input comes from a fixture file or a proptest
generator, the non panicking forms return
[`TestRequestError`](https://docs.rs/toxi-testing) instead:

```rust
use toxi_testing::{TestRequest, TestRequestError};

let bad = TestRequest::get("/").try_header("not a header name", "v");
assert!(matches!(bad, Err(TestRequestError::InvalidHeaderName(_))));

let good: Result<_, TestRequestError> = TestRequest::post("/users")
    .try_json(&serde_json::json!({ "name": "ada" }))?
    .try_build();
assert!(good.is_ok());
# Ok::<(), TestRequestError>(())
```

`try_header`, `try_json` and `try_build` are the three. There is no
`try_build_toxi`: build with `try_build` and convert, or use `build_toxi`
once the parts are known good.

Headers are stored in a `HeaderMap` and inserted, not appended, so calling
`.header("accept", ...)` twice keeps the second value only. `.json` sets
`content-type` after serializing, so a `.header("content-type", ...)` you
set earlier is overwritten and one you set afterwards wins.

## TestServer

`TestServer` wraps anything that is a tower `Service<ToxiRequest, Response =
ToxiResponse>` and is `Clone`. A `Router` is one, which is what
`test_router` is for:

```rust
# use toxi_core::{Request, Response, Result, Router};
# use toxi_testing::{test_router, TestRequest, TestServer};
# async fn h(_req: Request) -> Result<Response> { Ok(Response::ok()) }
# #[tokio::main] async fn main() {
let mut router = Router::new();
router.get("/", h);

let mut server = test_router(router);
let _ = server.call(TestRequest::get("/").build_toxi()).await;
# }
```

Two ways in:

- `call(ToxiRequest) -> Result<ToxiResponse>`, the one you want
- `call_http(http::Request<Full<Bytes>>) -> Result<ToxiResponse>`, which
  converts the body for you, so `TestRequest::build()` can go straight in

`call` takes `&mut self`, because tower's `ready()` does. One server
handles one request at a time. For concurrency, clone it or build another;
construction is a move and costs nothing.

### Testing a middleware stack

`TestServer::new` takes a service, not a router, so the thing under test can
be the whole stack:

```rust
# use toxi_core::{Request, Response, Result, Router, ToxiResponse};
# use toxi_testing::{TestRequest, TestServer};
# async fn h(_req: Request) -> Result<Response> { Ok(Response::text("hi")) }
use tower::ServiceExt;

# #[tokio::main] async fn main() {
let mut router = Router::new();
router.get("/", h);

// stand-in for a real layer: anything that is still a
// Service<ToxiRequest, Response = ToxiResponse> goes in
let stack = router.map_response(|mut res: ToxiResponse| {
    res.headers_mut().insert("x-stack", "1".parse().unwrap());
    res
});

let mut server = TestServer::new(stack);
let raw = server
    .call(TestRequest::get("/").build_toxi())
    .await
    .unwrap();

assert_eq!(raw.headers()["x-stack"], "1");
# }
```

In an application the layer is a real one, from `toxi-middleware` or your
own crate, and `ServiceBuilder::new().layer(..).service(router)` builds the
stack. `TestServer::new` takes it the same way. Both `tower` and the
middleware crate have to be in your own dev-dependencies: toxi-testing does
not re-export them.

### Errors come back as Err, not as a status

This is the one thing that surprises people. A handler that returns `Err`
and a path with no route both surface as `Err` out of `call`, because
nothing here is the part of the server that turns an error into a response
body:

```rust
# use toxi_core::{Error, Request, Response, Result, Router, StatusCode};
# use toxi_testing::{test_router, TestRequest};
async fn rejects(_req: Request) -> Result<Response> {
    Err(Error::BadRequest("name is required".into()))
}

# #[tokio::main] async fn main() {
let mut router = Router::new();
router.post("/users", rejects);
let mut server = test_router(router);

// ToxiResponse is not Debug, so reach for the error with .err()
let err = server
    .call(TestRequest::post("/users").build_toxi())
    .await
    .err()
    .expect("the handler rejected it");

// the error is the one the handler returned, so match it or read its status
assert!(matches!(err, Error::BadRequest(_)));
assert_eq!(err.status_code(), StatusCode::BAD_REQUEST);
assert!(err.to_string().contains("name is required"));

// and a route that does not exist lands in the same place
let err = server
    .call(TestRequest::get("/nope").build_toxi())
    .await
    .err()
    .expect("no such route");
assert_eq!(err.status_code(), StatusCode::NOT_FOUND);
# }
```

`unwrap_err` does not work on these: `ToxiResponse` is not `Debug`, so the
bound `unwrap_err` needs is not satisfied. `.err().expect(..)` reads about
the same and compiles.

A Toxi `Error` comes back out of `call` as itself, so `err.status_code()`
is the status the handler meant and `matches!` on the variant works. A
service whose error type is its own, which a tower layer over the router
may have, is wrapped in `Error::InternalServerError` carrying its Debug
text, because there is no status to read off it.

## TestResponse

`call` hands you a `ToxiResponse`, whose body is a stream. `TestResponse`
is that stream collected into a `Vec<u8>` so you can look at it more than
once:

```rust
# use toxi_core::StatusCode;
use toxi_testing::TestResponse;

# #[tokio::main] async fn main() {
let raw = toxi_core::ToxiResponse::json(serde_json::json!({ "ok": true }));
let response = TestResponse::from_toxi_response(raw).await;

response.assert_success();
response.assert_status(StatusCode::OK);

assert!(response.is_success());
assert_eq!(response.status(), StatusCode::OK);
assert_eq!(response.text().unwrap(), r#"{"ok":true}"#);
assert_eq!(response.body(), br#"{"ok":true}"#);

let parsed: serde_json::Value = response.json().unwrap();
assert_eq!(parsed["ok"], true);
# }
```

| Call | Returns |
|---|---|
| `status()` | `StatusCode` |
| `body()` | `&[u8]`, the collected body |
| `text()` | `Result<String, FromUtf8Error>` |
| `text_lossy()` | `String`, with replacement characters for invalid UTF-8 |
| `json::<T>()` | `Result<T, serde_json::Error>` |
| `is_success()` | `bool`, 2xx |
| `assert_status(expected)` | panics with both statuses in the message |
| `assert_success()` | panics with the status in the message |

`TestResponse::new(status, body)` builds one from parts, which is handy for
testing your own assertion helpers without a router in the way.

`from_toxi_response` panics if the body fails to collect. A body that
errors mid stream is a bug in the handler, and a panic in a test names the
line.

## The `test` re-export

The crate re-exports `tokio::test` as `toxi_testing::test`. A glob import
brings it into scope and `#[test]` then means `#[tokio::test]`:

```rust,ignore
use toxi_testing::*;

#[test]           // this is tokio::test, so async is allowed
async fn works() {
    // ...
}
```

That is convenient and it is also easy to misread. Importing names
explicitly, and writing `#[tokio::test]`, is the clearer habit, and it is
what the rest of this README does.

## What it does not test

Nothing here parses a request off the wire. The request you build is handed
to the service as a value, so framing, header folding, chunked transfer
encoding, keep-alive, HTTP/2, TLS and the server's error-to-response
rendering are all out of scope and want a real listener. What it does test
is routing, extraction, your handlers and any tower layer written against
Toxi's types, which is where the bugs you can fix usually are.

## 4.0.0

The toxi-db dependency is gone, so a test build no longer compiles sqlx
with the Postgres, MySQL and SQLite drivers to use none of them. Test
request bodies are built directly rather than boxed. See
[CHANGELOG.md](CHANGELOG.md).

[Docs](https://rust-toxi.dev/docs/toxi-testing) ·
[Repo](https://github.com/toxi-rs/toxi-testing) ·
[Changelog](https://github.com/toxi-rs/toxi-testing/blob/main/CHANGELOG.md)
