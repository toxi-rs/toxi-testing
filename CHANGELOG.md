# Changelog: `toxi-testing`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-testing](https://github.com/toxi-rs/toxi-testing/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

Test responses keep their headers, with assertions for them.

### Added

- `TestResponse` keeps the response headers: `header(name)`, `headers()`, `assert_header(name, value)` and `with_headers(map)`.

### Changed

- **Breaking:** needs toxi-core 4. The toxi-db and async-trait dependencies are removed, so test builds no longer compile database drivers. If a test uses toxi-db, add it to your own `[dev-dependencies]`.
- `TestServer::call` returns the handler's own `toxi_core::Error`, so `err.status_code()` and `matches!` on the variant work in tests. An error type from another layer is wrapped in `Error::InternalServerError`.
- `TestServer` takes a service whose response is a `Response` or an `http::Response<B>`, so a router under tower-http layers can be tested as it is.
- Test request bodies are built directly as a toxi-core `Body`.
- The minimum supported Rust version is now 1.89.

### Fixed

- A 404 or other handler error can be asserted on by status. 3.x turned every error from `TestServer::call` into a 500.

### Documentation

- The README walks through a complete test, JSON requests, asserting on errors and 404s, and testing a middleware stack. `docs/reference.md` lists every method. All examples are compiled as doctests.

## 3.1.1 - 2026-12-17

- The crate compiles. `tower` was declared without its `util` feature, so `ServiceExt` and `.ready()` did not resolve and the seven tests here had never run.
