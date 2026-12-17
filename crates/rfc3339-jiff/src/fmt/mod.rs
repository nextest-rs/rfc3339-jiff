// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Support for printing and parsing timestamps using the [RFC 3339] format.
//!
//! This is a lower-level, configurable parsing and printing module, laid out
//! like [`jiff::fmt::rfc2822`]. Most users are expected to use
//! [`Rfc3339Timestamp`]'s `FromStr` and `Display` implementations, which use
//! the default parser and printer, respectively.
//!
//! [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
//! [`Rfc3339Timestamp`]: crate::Rfc3339Timestamp

pub(crate) mod parser;
pub(crate) mod printer;
#[cfg(feature = "serde")]
pub mod serde;

pub use parser::DateTimeParser;
pub use printer::{DateTimePrinter, Precision, ZeroOffset};
