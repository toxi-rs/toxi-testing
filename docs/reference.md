# toxi-testing reference

## TestRequest

A request builder.

### Constructors

| Call | Method |
|---|---|
| `TestRequest::get(uri)` | GET |
| `TestRequest::post(uri)` | POST |
| `TestRequest::put(uri)` | PUT |
| `TestRequest::delete(uri)` | DELETE |
| `TestRequest::new(method, uri)` | any `toxi_core::Method` |

```rust
use toxi_core::Method;
use toxi_testing::TestRequest;

let _ = TestRequest::get("/users?page=2");
let _ = TestRequest::new(Method::PATCH, "/users/1");
```

### Builder methods

| Call | Does |
|---|---|
| `.header(name, value)` | sets a header, replacing any earlier value with the same name |
| `.json(&value)` | serializes `value` as the body and sets `content-type: application/json` |
| `.body(bytes)` | sets a raw body; headers are left alone |

`.json` sets `content-type` when it is called, so a later `.header("content-type", ..)`
wins over it and an earlier one is replaced.

### Building

| Call | Returns | Pass it to |
|---|---|---|
| `.build_toxi()` | `ToxiRequest` | `TestServer::call`, or any Toxi service |
| `.build()` | `http::Request<Full<Bytes>>` | `TestServer::call_http`, or anything that takes a plain `http` request |

### Panics and the try_ forms

`.header`, `.json` and `.build` panic on bad input: an invalid header name
or value, a value that fails to serialize, a URI that does not parse. In a
test that points straight at the line. When input comes from a file or a
generator, use `try_header`, `try_json` and `try_build`, which return
`TestRequestError`:

```rust
use toxi_testing::{TestRequest, TestRequestError};

let bad = TestRequest::get("/").try_header("not a header name", "v");
assert!(matches!(bad, Err(TestRequestError::InvalidHeaderName(_))));

let request = TestRequest::post("/users")
    .try_json(&serde_json::json!({ "name": "ada" }))?
    .try_build()?;
assert_eq!(request.headers()["content-type"], "application/json");
# Ok::<(), TestRequestError>(())
```

`TestRequestError` variants: `InvalidHeaderName`, `InvalidHeaderValue`,
`JsonSerialize` and `Build`.

## TestServer

Wraps any `Clone` tower `Service<ToxiRequest>` whose response is a
`ToxiResponse` or an `http::Response<B>`.

| Call | Does |
|---|---|
| `TestServer::new(service)` | wraps a router or a full middleware stack |
| `test_router(router)` | `TestServer::new` for a `Router` |
| `call(ToxiRequest)` | `Result<ToxiResponse>` |
| `call_http(http::Request<Full<Bytes>>)` | the same, for a request from `TestRequest::build()` |

```rust
# use toxi_core::{Request, Response, Result, Router};
# use toxi_testing::{test_router, TestRequest, TestResponse};
# async fn h(_req: Request) -> Result<Response> { Ok(Response::text("hi")) }
# #[tokio::main] async fn main() {
let mut router = Router::new();
router.get("/", h);
let mut server = test_router(router);

let raw = server.call_http(TestRequest::get("/").build()).await.unwrap();
let response = TestResponse::from_toxi_response(raw).await;
assert_eq!(response.text().unwrap(), "hi");
# }
```

`call` takes `&mut self`, so a server handles one request at a time. Clone
the server to send requests concurrently; cloning is cheap.

### Errors

A handler error, or a path with no route, is returned as `Err`. The error is
the `toxi_core::Error` the handler returned, so `matches!` on its variant and
`err.status_code()` both work. If a layer in your stack has its own error
type, that error is wrapped in `Error::InternalServerError` with its Debug
text.

## TestResponse

The response with its body read into memory, so you can inspect it as many
times as you like.

```rust
use toxi_core::StatusCode;
use toxi_testing::TestResponse;

# #[tokio::main] async fn main() {
let raw = toxi_core::ToxiResponse::json(serde_json::json!({ "ok": true }));
let response = TestResponse::from_toxi_response(raw).await;

assert_eq!(response.status(), StatusCode::OK);
assert_eq!(response.body(), br#"{"ok":true}"#);
let parsed: serde_json::Value = response.json().unwrap();
assert_eq!(parsed["ok"], true);
# }
```

| Call | Returns |
|---|---|
| `TestResponse::from_toxi_response(raw).await` | reads the body; panics if the body errors |
| `TestResponse::new(status, body)` | builds one by hand, handy for testing your own helpers |
| `status()` | `StatusCode` |
| `header(name)` | `Option<&str>`, the first value; name is case insensitive |
| `headers()` | `&HeaderMap` |
| `with_headers(map)` | replaces the headers, for one built by hand |
| `body()` | `&[u8]` |
| `text()` | `Result<String, FromUtf8Error>` |
| `text_lossy()` | `String`, invalid UTF-8 replaced |
| `json::<T>()` | `Result<T, serde_json::Error>` |
| `is_success()` | `true` for 2xx |
| `assert_status(expected)` | panics with both statuses if they differ |
| `assert_success()` | panics with the status if it is not 2xx |
| `assert_header(name, value)` | panics if the header is missing or differs |

`header` returns `None` for a value that is not visible ASCII. Use
`headers()` for raw bytes or repeated headers.

## The `test` re-export

`toxi_testing::test` is `tokio::test`. With `use toxi_testing::*;` in scope,
a plain `#[test]` becomes `#[tokio::test]` and may be `async`. Writing
`#[tokio::test]` yourself is clearer.
