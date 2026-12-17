// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

#![no_std]
#![warn(missing_docs)]
#![cfg_attr(doc_cfg, feature(doc_cfg))]

//! Strict [RFC 3339] timestamps on top of [`jiff`].
//!
//! # Motivation
//!
//! There are several different standards to represent timestamps as text, one
//! of the most common being [RFC 3339]. The [`jiff`] library comes with a
//! [parser](jiff::fmt::temporal) that accepts most [RFC 3339] timestamps, but
//! also a much broader set of other formats. Since Postel's law is overall [a
//! bad idea](https://en.wikipedia.org/wiki/Robustness_principle#Criticism),
//! accepting more than strictly necessary is often undesirable.
//!
//! This crate provides a [`jiff`] parser that accepts (almost) exactly the
//! grammar defined by [RFC 3339], as well as an [`Rfc3339Timestamp`] newtype.
//!
//! This project is not affiliated with `jiff`.
//!
//! ## What's accepted
//!
//! Some examples of timestamps accepted and rejected by the RFC and each
//! parser, as well as [`chrono`]:
#![doc = include_str!("../doc/accepted-timestamps.md")]
//!
//! # Examples
//!
//! The recommended approach is to use the [`Rfc3339Timestamp`] newtype, which
//! consists of a [`Timestamp`] and an [`Offset`] that together are verified to
//! be representable in [RFC 3339].
//!
//! ```
//! use jiff::{civil, tz};
//! use rfc3339_jiff::Rfc3339Timestamp;
//!
//! // Parse a timestamp using str::parse.
//! let timestamp: Rfc3339Timestamp = "2024-12-19T14:22:33.25-08:00".parse()?;
//! assert_eq!(timestamp.offset(), tz::offset(-8));
//! assert_eq!(
//!     timestamp.datetime(),
//!     civil::date(2024, 12, 19).at(14, 22, 33, 250_000_000),
//! );
//!
//! // Display it with ToString or fmt::Display.
//! assert_eq!(timestamp.to_string(), "2024-12-19T14:22:33.25-08:00");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Properties
//!
//! It is guaranteed that:
//!
//! - Every [RFC 3339] timestamp representable by [`jiff`] is accepted by the
//!   [`Rfc3339Timestamp`] parser.
//! - Every [`Rfc3339Timestamp`], when displayed, produces a valid [RFC 3339]
//!   timestamp.
//! - If an [`Rfc3339Timestamp`] is displayed without a precision (e.g., with
//!   `to_string()` or `{}`), then its parser will accept the resulting string,
//!   and the result will be equal to the original value. With a precision
//!   such as `{:.3}`, the parser still accepts the resulting string, but
//!   fractional digits may have been truncated.
//! - The display format is part of the public API of [`Rfc3339Timestamp`];
//!   any change to it will be treated as a semver-breaking change.
//! - If an [RFC 3339] timestamp is parsed and then displayed, the resulting
//!   text will be semantically equivalent to the original, with the following
//!   exceptions:
//!   - A second of `60` is displayed as `59` (with fractions preserved). For
//!     example, `2016-12-31T23:59:60.123Z` is displayed as
//!     `2016-12-31T23:59:59.123Z`.
//!   - Fractions smaller than a nanosecond are truncated. For example,
//!     `2021-04-01T10:52:37.1234567896Z` is displayed as
//!     `2021-04-01T10:52:37.123456789Z`.
//!   - [RFC 3339 §4.3] defines the `-00:00` UTC offset as representing
//!     an unknown local offset, as distinct from `Z` or `+00:00` which imply that
//!     "UTC is the preferred reference point for the specified time". But
//!     `2021-04-01T10:52:37-00:00` is displayed as `2021-04-01T10:52:37Z`.
//!     ([RFC 9557] changes `Z` to mean the same as `-00:00`. Under RFC 9557,
//!     `+00:00` loses its meaning when displayed as `Z`. This parser follows
//!     [RFC 3339].)
//!
//! It is _not_ guaranteed that:
//!
//! - [RFC 3339] timestamps not representable by [`jiff`] are accepted by the
//!   [`Rfc3339Timestamp`] parser. In particular, timestamps after
//!   `9999-12-30T22:00:00.999999999Z` cannot be represented by [`jiff`].
//! - If an [RFC 3339] timestamp is parsed and then displayed, the resulting
//!   text will be exactly the same as the original. For example, the
//!   [`Display`] implementation prints out as many fractional digits as are
//!   required to losslessly represent the timestamp, so trailing zeros are
//!   dropped: `.250` becomes `.25`.
//!
//! ### Equality and ordering
//!
//! The [`Eq`] implementation for [`Rfc3339Timestamp`] compares both the
//! timestamp and the offset, so two values that represent the same instant but
//! were written with different offsets are not equal:
//!
//! ```
//! # use rfc3339_jiff::Rfc3339Timestamp;
//! let pacific: Rfc3339Timestamp = "2024-12-19T14:22:33-08:00".parse()?;
//! let utc: Rfc3339Timestamp = "2024-12-19T22:22:33Z".parse()?;
//! assert_eq!(pacific.timestamp(), utc.timestamp());
//! assert_ne!(pacific, utc);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! [`Rfc3339Timestamp`] doesn't implement [`Ord`], because there is no
//! meaningful order between two values that represent the same instant with
//! different offsets. To compare or sort values, or to use them as keys in an
//! ordered map, use the instant returned by [`Rfc3339Timestamp::timestamp`]:
//!
//! ```
//! # use rfc3339_jiff::Rfc3339Timestamp;
//! let earlier: Rfc3339Timestamp = "2024-12-19T22:22:33Z".parse()?;
//! let later: Rfc3339Timestamp = "2024-12-19T14:22:34-08:00".parse()?;
//! assert!(earlier.timestamp() < later.timestamp());
//!
//! let mut timestamps = [later, earlier];
//! timestamps.sort_by_key(|timestamp| timestamp.timestamp());
//! assert_eq!(timestamps, [earlier, later]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Other output formats
//!
//! To print a timestamp in a format other than the one [`Display`] uses (while
//! still being valid [RFC 3339]), build a [`DateTimePrinter`]. For example,
//! this printer is configured to always write milliseconds, and to write a zero
//! offset as `+00:00` rather than `Z`:
//!
//! ```
//! use rfc3339_jiff::{
//!     Rfc3339Timestamp,
//!     fmt::{DateTimePrinter, Precision, ZeroOffset},
//! };
//!
//! let printer = DateTimePrinter::new()
//!     .precision(Precision::Fixed(3))
//!     .zero_offset(ZeroOffset::Numeric);
//! let timestamp: Rfc3339Timestamp = "2024-12-19T22:22:33Z".parse()?;
//! assert_eq!(
//!     printer.rfc3339_timestamp_to_string(&timestamp),
//!     "2024-12-19T22:22:33.000+00:00",
//! );
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Converting to and from jiff types
//!
//! An [`Rfc3339Timestamp`] can be converted into [`jiff`]'s native
//! [`Timestamp`] or [`ZonedDateTime`], using `From`.
//!
//! You can also work with [`jiff`] types directly.
//!
//! * To parse a string into a [`ZonedDateTime`], use
//!   [`DateTimeParser::parse_zoned_datetime`].
//! * To print a [`ZonedDateTime`] back into a string, use
//!   [`DateTimePrinter::zoned_datetime_to_string`].
//!
//! For example:
//!
//! ```
//! use jiff::tz;
//! use rfc3339_jiff::fmt::{DateTimeParser, DateTimePrinter};
//!
//! let zdt = DateTimeParser::new().parse_zoned_datetime("2024-12-19T14:22:33-08:00")?;
//! assert_eq!(zdt.offset(), tz::offset(-8));
//!
//! let printed = DateTimePrinter::new().zoned_datetime_to_string(&zdt)?;
//! assert_eq!(printed, "2024-12-19T14:22:33-08:00");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The tradeoff of working with the [`jiff`] types is that it isn't guaranteed
//! that every value is representable in [RFC 3339]. See [`RangeError`] for the
//! possible errors, and [`Rfc3339Timestamp::new`] for examples.
//!
//! # Features
//!
//! - `std`: Enables [`Rfc3339Timestamp::now_utc`]. This also turns on the
//!   `alloc` feature, and the `std` feature of [`jiff`] (and of [`serde_core`]
//!   if the `serde` feature is enabled). _Enabled by default._
//! - `alloc`: Enables the parts of this crate that allocate memory; see
//!   [No-std support](#no-std-support) below. This also turns on the
//!   `alloc` feature of [`jiff`] (and of [`serde_core`] if the `serde` feature
//!   is enabled). _Enabled by default._
//! - `serde`: [`serde_core`] support. _Disabled by default._
//! - `proptest1`: [`proptest`] support. With this feature enabled,
//!   [`Rfc3339Timestamp`] implements [`Arbitrary`]. This feature only builds
//!   for targets that have `std`, because [`proptest`] is built with its `std`
//!   feature. _Disabled by default._
//!
//! # No-std support
//!
//! This crate is `no_std`, and works without the `std` and `alloc` features.
//!
//! Without `std`, [`Rfc3339Timestamp::now_utc`] isn't available.
//!
//! Without `alloc`, the crate doesn't allocate memory. This has the following
//! consequences:
//!
//! - [`ParseError`] can't store a copy of the input, leading to worse error
//!   messages that don't include the input. (The message still includes what
//!   went wrong and at which byte offset.)
//! - The methods on [`DateTimePrinter`] that return a `String` aren't
//!   available. To format a timestamp, use
//!   [`DateTimePrinter::print_rfc3339_timestamp`] or the [`Display`]
//!   implementation.
//! - [`jiff`] is more limited as well. See [jiff's crate
//!   features](jiff#crate-features) for details.
//!
//! # Minimum supported Rust version (MSRV)
//!
//! The MSRV is currently Rust 1.85. We aim to have a conservative MSRV policy
//! that mostly follows [`jiff`]'s.
//!
//! [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
//! [RFC 3339 §4.3]: https://www.rfc-editor.org/info/rfc3339/#section-4.3
//! [`Timestamp`]: jiff::Timestamp
//! [`Offset`]: jiff::tz::Offset
//! [`ZonedDateTime`]: jiff::ZonedDateTime
//! [`Display`]: core::fmt::Display
//! [`DateTimeParser::parse_zoned_datetime`]: crate::fmt::DateTimeParser::parse_zoned_datetime
//! [`DateTimePrinter`]: crate::fmt::DateTimePrinter
//! [`DateTimePrinter::zoned_datetime_to_string`]: crate::fmt::DateTimePrinter::zoned_datetime_to_string
//! [`DateTimePrinter::print_rfc3339_timestamp`]: crate::fmt::DateTimePrinter::print_rfc3339_timestamp
//! [`Arbitrary`]: proptest::arbitrary::Arbitrary

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

mod error;
pub mod fmt;
#[cfg(feature = "proptest1")]
mod proptest_impls;
#[cfg(feature = "serde")]
mod serde_impls;
mod timestamp;

pub use error::{Field, InvalidField, Malformed, ParseError, ParseErrorKind, RangeError};
pub use timestamp::Rfc3339Timestamp;
