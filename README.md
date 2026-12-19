# toxi-testing

Build a request, call a router in process, assert on what comes back. No
socket, no port, no server task.

```toml
[dev-dependencies]
toxi-testing = "4"
```

```rust
use toxi_core::{Request, Response, Result, Router};
use toxi_testing::{test_router, TestRequest};

async fn ping(_req: Request) -> Result<Response> {
    Ok(Response::text("pong"))
}

#[tokio::test]
async fn ping_route_responds() {
    let mut router = Router::new();
    router.get("/ping", ping);
    let mut server = test_router(router);
    let resp = server.call(TestRequest::get("/ping").build_toxi()).await.unwrap();
    assert_eq!(resp.status(), http::StatusCode::OK);
}
```

`TestRequest` takes `get`, `post`, `put`, `delete`, then `header`, `json`
and `body`. `TestResponse` gives you `status`, `body`, `text`, `json::<T>`
and the `assert_status` and `assert_success` helpers.

`TestServer::new` wraps any tower service, so it is not limited to a
`Router`: put your middleware stack in and test that instead.

It exercises the router and your handlers, not the HTTP layer. Nothing here
parses a request off the wire, so framing, keep-alive, chunked encoding,
TLS and HTTP/2 are out of scope and want a real listener.

[Docs](https://rust-toxi.dev/docs/toxi-testing) ·
[Repo](https://github.com/toxi-rs/toxi-testing) ·
[Changelog](https://github.com/toxi-rs/toxi-testing/blob/main/CHANGELOG.md)
