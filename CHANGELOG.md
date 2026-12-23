# Changelog: `toxi-testing`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-testing](https://github.com/toxi-rs/toxi-testing/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

### Fixed

- `TestServer::call` rewrapped every service error as `Error::InternalServerError`, so `err.status_code()` read 500 whatever the handler returned and a 404 could not be asserted on by status. The original variant survived only as Debug text inside the message, which meant the harness lied about the one thing a test most wants to check. The boxed error is downcast back to a Toxi `Error` and returned as itself, so `matches!(err, Error::NotFound(_))` and `err.status_code()` both work. A service with an error type of its own is still wrapped, because there is no status to read off it.

### Documentation

- The README showed one request and named the remaining methods in a sentence. It now carries a complete worked test, the request builder in full including the three non panicking forms, the server including `call_http` and wrapping a middleware stack rather than a bare router, and every method on the response. 42 lines to 348, all of it compiled as doctests.
- Documented that a handler returning `Err`, and a path with no route, both come back as `Err` out of `TestServer::call` rather than as a response with a status on it, and that the error is the handler's own so its variant and status can be asserted on. Also that `ToxiResponse` is not `Debug`, so the assertion is `.err().expect(..)` and not `unwrap_err`.
- Documented that `TestServer::call` hands back a `ToxiResponse` whose body is a one-shot stream, and that `TestResponse::from_toxi_response` is what collects it so the status, bytes, text and parsed JSON can be read off one value. Headers do not survive that conversion.
- Documented the `tokio::test` re-export: a glob import of this crate makes `#[test]` mean `#[tokio::test]`.

### Changed

- Test requests build their body directly instead of boxing a `Full<Bytes>` through `Body::new`, which is one allocation less per test request and follows `Body` becoming a concrete enum in toxi-core.
- The `async-trait` dependency is gone. Nothing in the crate wrote an `#[async_trait]` impl, so it was compiled into every test build for nothing.
- **Breaking:** the toxi-db dependency is gone. It was declared and never used, so every test build of every Toxi application was compiling sqlx with the Postgres, MySQL and SQLite drivers for nothing. Needs toxi-core 4.

## 3.1.1 - 2026-12-17

- The crate compiles. `tower` was declared without its `util` feature, so `ServiceExt` and `.ready()` did not resolve and the seven tests here had never run.
