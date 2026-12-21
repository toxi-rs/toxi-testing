# Changelog: `toxi-testing`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-testing](https://github.com/toxi-rs/toxi-testing/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

### Changed

- Test requests build their body directly instead of boxing a `Full<Bytes>` through `Body::new`, which is one allocation less per test request and follows `Body` becoming a concrete enum in toxi-core.
- **Breaking:** the toxi-db dependency is gone. It was declared and never used, so every test build of every Toxi application was compiling sqlx with the Postgres, MySQL and SQLite drivers for nothing. Needs toxi-core 4.

## 3.1.1 - 2026-12-17

- The crate compiles. `tower` was declared without its `util` feature, so `ServiceExt` and `.ready()` did not resolve and the seven tests here had never run.
