# Changelog — `toxi-testing`

Per-crate history extracted from the monolith changelog
([meshackbahati/toxi](https://github.com/meshackbahati/toxi/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 3.2.0 - 2026-12-17

- The crate compiles. `tower` was declared without its `util` feature, so `ServiceExt` and `.ready()` did not resolve and the seven tests here had never run.
