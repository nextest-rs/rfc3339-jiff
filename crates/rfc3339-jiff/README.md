<!-- cargo-sync-rdme title [[ -->
# rfc3339-jiff
<!-- cargo-sync-rdme ]] -->
<!-- cargo-sync-rdme badge [[ -->
![License: Apache-2.0 OR MIT](https://img.shields.io/crates/l/rfc3339-jiff.svg?)
[![crates.io](https://img.shields.io/crates/v/rfc3339-jiff.svg?logo=rust)](https://crates.io/crates/rfc3339-jiff)
[![docs.rs](https://img.shields.io/docsrs/rfc3339-jiff.svg?logo=docs.rs)](https://docs.rs/rfc3339-jiff)
[![Rust: ^1.85.0](https://img.shields.io/badge/rust-%5E1.85.0-93450a.svg?logo=rust)](https://doc.rust-lang.org/cargo/reference/manifest.html#the-rust-version-field)
<!-- cargo-sync-rdme ]] -->
<!-- cargo-sync-rdme rustdoc [[ -->
Strict [RFC 3339] timestamps on top of [`jiff`].

## Motivation

There are several different standards to represent timestamps as text, one
of the most common being [RFC 3339]. The [`jiff`] library comes with a
[parser][jiff::fmt::temporal] that accepts most [RFC 3339] timestamps, but
also a much broader set of other formats. Since Postel’s law is overall [a
bad idea](https://en.wikipedia.org/wiki/Robustness_principle#Criticism),
accepting more than strictly necessary is often undesirable.

This crate provides a [`jiff`] parser that accepts (almost) exactly the
grammar defined by [RFC 3339], as well as an [`Rfc3339Timestamp`] newtype.

This project is not affiliated with `jiff`.

### What’s accepted

Some examples of timestamps accepted and rejected by the RFC and each
parser, as well as [`chrono`]:

|timestamp|accepted by [RFC 3339]|accepted by `rfc3339-jiff`|accepted by [`chrono`]|accepted by [`jiff::Timestamp`]|
|---------|------------|--------------------------|------------|------------|
|`2021-04-01T10:52:37Z`|✅|✅|✅|✅|
|`2021-04-01T10:52:37.123456789-08:00`|✅|✅|✅|✅|
|`2021-04-01 10:52:37Z`[^space]|✅|✅|✅|✅|
|`2021-04-01t10:52:37z`|✅|✅|✅|✅|
|`2016-12-31T23:59:60Z`[^leap]|✅|✅|✅|✅|
|`2021-04-01T10:52:37.1234567891Z`|✅|✅|✅|❌|
|`9999-12-31T23:59:59Z`[^max]|✅|❌|✅|❌|
|`2021-04-01T10:52:37−08:00`[^minus]|❌|❌|✅|❌|
|`2021-04-01T10:52:37,123Z`|❌|❌|❌|✅|
|`2021-04-01T10:52:37-0800`|❌|❌|❌|✅|
|`2021-04-01T10:52:37-08`|❌|❌|❌|✅|
|`2021-04-01T10:52:37+05:30:00`|❌|❌|❌|✅|
|`2021-04-01T10:52Z`|❌|❌|❌|✅|
|`20210401T105237Z`|❌|❌|❌|✅|
|`+002021-04-01T10:52:37Z`|❌|❌|❌|✅|
|`2021-04-01T10:52:37Z[UTC]`[^rfc9557]|❌|❌|❌|✅|
|`2021-04-01T10:52:37-08:00[America/Los_Angeles]`[^rfc9557]|❌|❌|❌|✅|
|`2021-04-01T10:52:37`|❌|❌|❌|❌|
|`2021-04-01`|❌|❌|❌|❌|

[^space]: [RFC 3339] requires `T`, but a note in section 5.6 lets applications
    use a space instead for readability.

[^leap]: `rfc3339-jiff` and [`jiff`] read a leap second as `:59`, keeping any
    fraction, since jiff can’t represent leap seconds. As a result,
    `2016-12-31T23:59:60.2Z` sorts before `2016-12-31T23:59:59.7Z`, even though it
    happened later.

[^max]: This instant is past the largest one jiff can represent.

[^minus]: The offset starts with U+2212 MINUS SIGN rather than an ASCII
    hyphen.

[^rfc9557]: The bracketed suffix comes from [RFC 9557], which extends
    [RFC 3339] with annotations such as a time zone name. [RFC 3339] itself
    doesn’t allow it.

## Examples

The recommended approach is to use the [`Rfc3339Timestamp`] newtype, which
consists of a [`Timestamp`] and an [`Offset`] that together are verified to
be representable in [RFC 3339].

````rust
use jiff::{civil, tz};
use rfc3339_jiff::Rfc3339Timestamp;

// Parse a timestamp using str::parse.
let timestamp: Rfc3339Timestamp = "2024-12-19T14:22:33.25-08:00".parse()?;
assert_eq!(timestamp.offset(), tz::offset(-8));
assert_eq!(
    timestamp.datetime(),
    civil::date(2024, 12, 19).at(14, 22, 33, 250_000_000),
);

// Display it with ToString or fmt::Display.
assert_eq!(timestamp.to_string(), "2024-12-19T14:22:33.25-08:00");
````

### Properties

It is guaranteed that:

* Every [RFC 3339] timestamp representable by [`jiff`] is accepted by the
  [`Rfc3339Timestamp`] parser.
* Every [`Rfc3339Timestamp`], when displayed, produces a valid [RFC 3339]
  timestamp.
* If an [`Rfc3339Timestamp`] is displayed without a precision (e.g., with
  `to_string()` or `{}`), then its parser will accept the resulting string,
  and the result will be equal to the original value. With a precision
  such as `{:.3}`, the parser still accepts the resulting string, but
  fractional digits may have been truncated.
* The display format is part of the public API of [`Rfc3339Timestamp`];
  any change to it will be treated as a semver-breaking change.
* If an [RFC 3339] timestamp is parsed and then displayed, the resulting
  text will be semantically equivalent to the original, with the following
  exceptions:
  * A second of `60` is displayed as `59` (with fractions preserved). For
    example, `2016-12-31T23:59:60.123Z` is displayed as
    `2016-12-31T23:59:59.123Z`.
  * Fractions smaller than a nanosecond are truncated. For example,
    `2021-04-01T10:52:37.1234567896Z` is displayed as
    `2021-04-01T10:52:37.123456789Z`.
  * [RFC 3339 §4.3] defines the `-00:00` UTC offset as representing
    an unknown local offset, as distinct from `Z` or `+00:00` which imply that
    “UTC is the preferred reference point for the specified time”. But
    `2021-04-01T10:52:37-00:00` is displayed as `2021-04-01T10:52:37Z`.
    ([RFC 9557] changes `Z` to mean the same as `-00:00`. Under RFC 9557,
    `+00:00` loses its meaning when displayed as `Z`. This parser follows
    [RFC 3339].)

It is *not* guaranteed that:

* [RFC 3339] timestamps not representable by [`jiff`] are accepted by the
  [`Rfc3339Timestamp`] parser. In particular, timestamps after
  `9999-12-30T22:00:00.999999999Z` cannot be represented by [`jiff`].
* If an [RFC 3339] timestamp is parsed and then displayed, the resulting
  text will be exactly the same as the original. For example, the
  [`Display`] implementation prints out as many fractional digits as are
  required to losslessly represent the timestamp, so trailing zeros are
  dropped: `.250` becomes `.25`.

#### Equality and ordering

The [`Eq`] implementation for [`Rfc3339Timestamp`] compares both the
timestamp and the offset, so two values that represent the same instant but
were written with different offsets are not equal:

````rust
let pacific: Rfc3339Timestamp = "2024-12-19T14:22:33-08:00".parse()?;
let utc: Rfc3339Timestamp = "2024-12-19T22:22:33Z".parse()?;
assert_eq!(pacific.timestamp(), utc.timestamp());
assert_ne!(pacific, utc);
````

[`Rfc3339Timestamp`] doesn’t implement [`Ord`], because there is no
meaningful order between two values that represent the same instant with
different offsets. To compare or sort values, or to use them as keys in an
ordered map, use the instant returned by [`Rfc3339Timestamp::timestamp`]:

````rust
let earlier: Rfc3339Timestamp = "2024-12-19T22:22:33Z".parse()?;
let later: Rfc3339Timestamp = "2024-12-19T14:22:34-08:00".parse()?;
assert!(earlier.timestamp() < later.timestamp());

let mut timestamps = [later, earlier];
timestamps.sort_by_key(|timestamp| timestamp.timestamp());
assert_eq!(timestamps, [earlier, later]);
````

### Other output formats

To print a timestamp in a format other than the one [`Display`] uses (while
still being valid [RFC 3339]), build a [`DateTimePrinter`]. For example,
this printer is configured to always write milliseconds, and to write a zero
offset as `+00:00` rather than `Z`:

````rust
use rfc3339_jiff::{
    Rfc3339Timestamp,
    fmt::{DateTimePrinter, Precision, ZeroOffset},
};

let printer = DateTimePrinter::new()
    .precision(Precision::Fixed(3))
    .zero_offset(ZeroOffset::Numeric);
let timestamp: Rfc3339Timestamp = "2024-12-19T22:22:33Z".parse()?;
assert_eq!(
    printer.rfc3339_timestamp_to_string(&timestamp),
    "2024-12-19T22:22:33.000+00:00",
);
````

### Converting to and from jiff types

An [`Rfc3339Timestamp`] can be converted into [`jiff`]’s native
[`Timestamp`] or [`ZonedDateTime`], using `From`.

You can also work with [`jiff`] types directly.

* To parse a string into a [`ZonedDateTime`], use
  [`DateTimeParser::parse_zoned_datetime`].
* To print a [`ZonedDateTime`] back into a string, use
  [`DateTimePrinter::zoned_datetime_to_string`].

For example:

````rust
use jiff::tz;
use rfc3339_jiff::fmt::{DateTimeParser, DateTimePrinter};

let zdt = DateTimeParser::new().parse_zoned_datetime("2024-12-19T14:22:33-08:00")?;
assert_eq!(zdt.offset(), tz::offset(-8));

let printed = DateTimePrinter::new().zoned_datetime_to_string(&zdt)?;
assert_eq!(printed, "2024-12-19T14:22:33-08:00");
````

The tradeoff of working with the [`jiff`] types is that it isn’t guaranteed
that every value is representable in [RFC 3339]. See [`RangeError`] for the
possible errors, and [`Rfc3339Timestamp::new`] for examples.

## Features

* `std`: Enables [`Rfc3339Timestamp::now_utc`]. This also turns on the
  `alloc` feature, and the `std` feature of [`jiff`] (and of [`serde_core`]
  if the `serde` feature is enabled). *Enabled by default.*
* `alloc`: Enables the parts of this crate that allocate memory; see
  [No-std support](#no-std-support) below. This also turns on the
  `alloc` feature of [`jiff`] (and of [`serde_core`] if the `serde` feature
  is enabled). *Enabled by default.*
* `serde`: [`serde_core`] support. *Disabled by default.*
* `proptest1`: [`proptest`] support. With this feature enabled,
  [`Rfc3339Timestamp`] implements [`Arbitrary`]. This feature only builds
  for targets that have `std`, because [`proptest`] is built with its `std`
  feature. *Disabled by default.*

## No-std support

This crate is `no_std`, and works without the `std` and `alloc` features.

Without `std`, [`Rfc3339Timestamp::now_utc`] isn’t available.

Without `alloc`, the crate doesn’t allocate memory. This has the following
consequences:

* [`ParseError`] can’t store a copy of the input, leading to worse error
  messages that don’t include the input. (The message still includes what
  went wrong and at which byte offset.)
* The methods on [`DateTimePrinter`] that return a `String` aren’t
  available. To format a timestamp, use
  [`DateTimePrinter::print_rfc3339_timestamp`] or the [`Display`]
  implementation.
* [`jiff`] is more limited as well. See [jiff’s crate
  features][jiff#crate-features] for details.

## Minimum supported Rust version (MSRV)

The MSRV is currently Rust 1.85. We aim to have a conservative MSRV policy
that mostly follows [`jiff`]’s.

[RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
[`jiff`]: https://docs.rs/jiff/1.0.1/jiff/index.html "mod jiff"
[jiff::fmt::temporal]: https://docs.rs/jiff/1.0.1/jiff/fmt/temporal/index.html "mod jiff::fmt::temporal"
[`Rfc3339Timestamp`]: https://docs.rs/rfc3339-jiff/0.2.0/rfc3339_jiff/timestamp/struct.Rfc3339Timestamp.html "struct rfc3339_jiff::timestamp::Rfc3339Timestamp"
[`chrono`]: https://docs.rs/chrono/latest/chrono/struct.DateTime.html#method.parse_from_rfc3339
[`jiff::Timestamp`]: https://docs.rs/jiff/1.0.1/jiff/timestamp/struct.Timestamp.html "struct jiff::timestamp::Timestamp"
[RFC 9557]: https://www.rfc-editor.org/info/rfc9557/
[`Timestamp`]: https://docs.rs/jiff/1.0.1/jiff/timestamp/struct.Timestamp.html "struct jiff::timestamp::Timestamp"
[`Offset`]: https://docs.rs/jiff/1.0.1/jiff/tz/offset/struct.Offset.html "struct jiff::tz::offset::Offset"
[RFC 3339 §4.3]: https://www.rfc-editor.org/info/rfc3339/#section-4.3
[`Display`]: https://doc.rust-lang.org/stable/core/fmt/trait.Display.html "trait core::fmt::Display"
[`Eq`]: https://doc.rust-lang.org/stable/core/cmp/trait.Eq.html "trait core::cmp::Eq"
[`Ord`]: https://doc.rust-lang.org/stable/core/cmp/trait.Ord.html "trait core::cmp::Ord"
[`Rfc3339Timestamp::timestamp`]: https://docs.rs/rfc3339-jiff/0.2.0/rfc3339_jiff/timestamp/struct.Rfc3339Timestamp.html#method.timestamp "method rfc3339_jiff::timestamp::Rfc3339Timestamp::timestamp"
[`DateTimePrinter`]: https://docs.rs/rfc3339-jiff/0.2.0/rfc3339_jiff/fmt/printer/struct.DateTimePrinter.html "struct rfc3339_jiff::fmt::printer::DateTimePrinter"
[`ZonedDateTime`]: https://docs.rs/jiff/1.0.1/jiff/zoned/struct.ZonedDateTime.html "struct jiff::zoned::ZonedDateTime"
[`DateTimeParser::parse_zoned_datetime`]: https://docs.rs/rfc3339-jiff/0.2.0/rfc3339_jiff/fmt/parser/struct.DateTimeParser.html#method.parse_zoned_datetime "method rfc3339_jiff::fmt::parser::DateTimeParser::parse_zoned_datetime"
[`DateTimePrinter::zoned_datetime_to_string`]: https://docs.rs/rfc3339-jiff/0.2.0/rfc3339_jiff/fmt/printer/struct.DateTimePrinter.html#method.zoned_datetime_to_string "method rfc3339_jiff::fmt::printer::DateTimePrinter::zoned_datetime_to_string"
[`RangeError`]: https://docs.rs/rfc3339-jiff/0.2.0/rfc3339_jiff/error/enum.RangeError.html "enum rfc3339_jiff::error::RangeError"
[`Rfc3339Timestamp::new`]: https://docs.rs/rfc3339-jiff/0.2.0/rfc3339_jiff/timestamp/struct.Rfc3339Timestamp.html#method.new "associated function rfc3339_jiff::timestamp::Rfc3339Timestamp::new"
[`Rfc3339Timestamp::now_utc`]: https://docs.rs/rfc3339-jiff/0.2.0/rfc3339_jiff/timestamp/struct.Rfc3339Timestamp.html#method.now_utc "associated function rfc3339_jiff::timestamp::Rfc3339Timestamp::now_utc"
[`serde_core`]: https://docs.rs/serde_core/1.0.230/serde_core/index.html "mod serde_core"
[`proptest`]: https://docs.rs/proptest/1.11.0/proptest/index.html "mod proptest"
[`Arbitrary`]: https://docs.rs/proptest/1.11.0/proptest/arbitrary/traits/trait.Arbitrary.html "trait proptest::arbitrary::traits::Arbitrary"
[`ParseError`]: https://docs.rs/rfc3339-jiff/0.2.0/rfc3339_jiff/error/struct.ParseError.html "struct rfc3339_jiff::error::ParseError"
[`DateTimePrinter::print_rfc3339_timestamp`]: https://docs.rs/rfc3339-jiff/0.2.0/rfc3339_jiff/fmt/printer/struct.DateTimePrinter.html#method.print_rfc3339_timestamp "method rfc3339_jiff::fmt::printer::DateTimePrinter::print_rfc3339_timestamp"
[jiff#crate-features]: https://docs.rs/jiff/1.0.1/jiff/index.html "mod jiff"
<!-- cargo-sync-rdme ]] -->

## Contributing

See the [CONTRIBUTING](../../CONTRIBUTING.md) file for how to help out.

## License

This project is available under the terms of either the [Apache 2.0 license](../../LICENSE-APACHE) or
the [MIT license](../../LICENSE-MIT).
