# Changelog

<!-- next-header -->
## Unreleased - ReleaseDate

## [0.2.0] - 2026-12-17

### Changed

- Drop `PartialOrd` and `Ord` from `Rfc3339Timestamp` because it doesn't really make sense to have.

### Changed

- `Rfc3339Timestamp` no longer implements `Ord` and `PartialOrd`. The previous order compared the instant first and then the offset, so for two values at the same instant, `a <= b` depended on which offsets they were written with. To compare or sort values, or to key an ordered map, use the instant returned by `Rfc3339Timestamp::timestamp`. `Eq` and `Hash` are unchanged, and still include the offset.

## [0.1.0] - 2026-12-17

Initial release.

<!-- next-url -->
[0.2.0]: https://github.com/nextest-rs/rfc3339-jiff/releases/tag/rfc3339-jiff-0.2.0
[0.1.0]: https://github.com/nextest-rs/rfc3339-jiff/releases/tag/rfc3339-jiff-0.1.0
