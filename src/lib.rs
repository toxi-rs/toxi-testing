//! Test a Toxi app without starting a server.
//!
//! Build a request with [`TestRequest`], send it through a [`TestServer`]
//! wrapping your router or your whole middleware stack, and read the answer
//! into a [`TestResponse`] to assert on. No port is opened.
//!
//! ```rust
//! use toxi_core::{Request, Response, Result, Router, StatusCode};
//! use toxi_testing::{test_router, TestRequest, TestResponse};
//!
//! async fn ping(_req: Request) -> Result<Response> {
//!     Ok(Response::text("pong"))
//! }
//!
//! # #[tokio::main]
//! # async fn main() {
//! let mut router = Router::new();
//! router.get("/ping", ping);
//! let mut server = test_router(router);
//!
//! let raw = server
//!     .call(TestRequest::get("/ping").build_toxi())
//!     .await
//!     .expect("the handler returned Ok");
//! let response = TestResponse::from_toxi_response(raw).await;
//!
//! response.assert_status(StatusCode::OK);
//! assert_eq!(response.text().unwrap(), "pong");
//! # }
//! ```
//!
//! # What goes where
//!
//! - [`TestRequest`] builds the request. `header`, `json` and `build` panic
//!   on bad input; `try_header`, `try_json` and `try_build` return
//!   [`TestRequestError`] instead.
//! - [`TestServer`] calls any tower `Service<ToxiRequest>` whose response
//!   is a `ToxiResponse` or an `http::Response`, so you can test a bare
//!   [`Router`] or a full stack, tower-http layers included.
//!   [`test_router`] is the shorthand for a `Router`.
//! - [`TestResponse`] holds the status, headers and body, read once, so you
//!   can check headers, the bytes, the text and the parsed JSON.
//!
//! # Errors come back as `Err`
//!
//! A handler that returns `Err`, and a path with no route, come back as
//! `Err` from [`TestServer::call`], not as a response with an error status.
//! The error is the one the handler returned, so `err.status_code()` and
//! `matches!` on the variant both work.
//!
//! [`Router`]: toxi_core::Router

/// The README and the pages under `docs/` are compiled by `cargo test --doc`.
#[cfg(doctest)]
mod prose {
    #[doc = include_str!("../README.md")]
    pub struct Readme;

    #[doc = include_str!("../docs/reference.md")]
    pub struct Reference;
}

/// Test request builder module, provides [`TestRequest`] and [`TestRequestError`].
pub mod request;
/// Test response wrapper module, provides [`TestResponse`].
pub mod response;
/// Test server module, provides [`TestServer`] and [`test_router`].
pub mod server;

/// Re-export [`TestRequest`] and [`TestRequestError`] at crate root.
pub use request::{TestRequest, TestRequestError};
/// Re-export [`TestResponse`] at crate root.
pub use response::TestResponse;
/// Re-export [`TestServer`] and [`test_router`] at crate root.
pub use server::{TestServer, test_router};

/// Re-export of `tokio::test`, so a glob import makes `#[test]` async.
///
/// With `use toxi_testing::*;` in scope, `#[test]` means `#[tokio::test]`.
/// Writing `#[tokio::test]` yourself is clearer.
pub use tokio::test;
