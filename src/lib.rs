//! In-process testing for Toxi applications.
//!
//! Build a request with [`TestRequest`], hand it to a [`TestServer`] wrapped
//! round your router or your whole middleware stack, and collect the answer
//! into a [`TestResponse`] to assert on. No socket is opened and no server
//! task is spawned, so a test is as fast as a function call.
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
//! - [`TestRequest`] builds the request. The plain methods panic on bad
//!   input, which is what you want in a test; `try_header`, `try_json` and
//!   `try_build` return [`TestRequestError`] instead.
//! - [`TestServer`] calls any tower `Service<ToxiRequest, Response =
//!   ToxiResponse>`, so the thing under test can be a bare [`Router`] or a
//!   full stack. [`test_router`] is the shorthand for a `Router`.
//! - [`TestResponse`] collects the streamed body once so you can read the
//!   status, the bytes, the text and the parsed JSON from the same value.
//!
//! # A handler error is an `Err`
//!
//! Nothing in this crate is the part of the server that renders an error as
//! a response body, so a handler that returns `Err`, and a path with no
//! route, both come back as `Err` from [`TestServer::call`] rather than as a
//! response with a 4xx on it. The error is the one the handler returned, so
//! `err.status_code()` reads the status it meant. The README works through
//! it.
//!
//! [`Router`]: toxi_core::Router

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeExamples;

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
/// `use toxi_testing::*;` brings this into scope and `#[test]` then resolves
/// to it rather than to the one in the prelude. Convenient, and easy to
/// misread six months later: importing names explicitly and writing
/// `#[tokio::test]` says the same thing out loud.
pub use tokio::test;
