# Changelog: `toxi-testing`

Per-crate history extracted from the monolith changelog
([toxi-rs/toxi-testing](https://github.com/toxi-rs/toxi-testing/blob/main/CHANGELOG.md)),
which remains the full documentation hub.

## 4.0.0 - 2026-12-18

### Changed

- Needs toxi-core 4 and toxi-db 4. Nothing else changed.

## 3.1.1 - 2026-12-17

- The crate compiles. `tower` was declared without its `util` feature, so `ServiceExt` and `.ready()` did not resolve and the seven tests here had never run.
