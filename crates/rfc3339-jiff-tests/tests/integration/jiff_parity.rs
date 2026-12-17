// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Tests for parity with jiff's `Timestamp` parser.

use jiff::Timestamp;
use proptest::{prelude::*, sample::select};
use rfc3339_jiff::{
    Rfc3339Timestamp,
    fmt::{DateTimePrinter, Precision, ZeroOffset},
};
use test_strategy::proptest;

/// Generates inputs that this crate accepts, in the forms where jiff's parser
/// could plausibly differ:
///
/// * A second of 60.
/// * A lowercase `t` or a space as the separator.
/// * All the different ways to have a zero offset.
fn accepted_input_strategy() -> impl Strategy<Value = String> {
    (
        any::<Rfc3339Timestamp>(),
        // Fractions have at most nine digits, because jiff rejects longer ones.
        0u8..=9,
        select(vec!["T", "t", " "]),
        any::<bool>(),
        select(vec!["Z", "z", "+00:00", "-00:00"]),
    )
        .prop_map(
            |(value, fraction_digits, separator, leap_second, zero_offset)| {
                let mut input = DateTimePrinter::new()
                    .precision(Precision::Fixed(fraction_digits))
                    .zero_offset(ZeroOffset::Numeric)
                    .rfc3339_timestamp_to_string(&value);
                // The printer's output always starts with
                // `YYYY-MM-DDTHH:MM:SS`, so the separator is at byte 10 and the
                // seconds are at bytes 17 and 18.
                input.replace_range(10..11, separator);
                if leap_second && &input[17..19] == "59" {
                    input.replace_range(17..19, "60");
                }
                if let Some(rest) = input.strip_suffix("+00:00") {
                    input = format!("{rest}{zero_offset}");
                }
                input
            },
        )
}

#[proptest(cases = 8192)]
fn accepted_inputs_parse_like_jiff(#[strategy(accepted_input_strategy())] input: String) {
    let value: Rfc3339Timestamp = input.parse().map_err(|error| {
        TestCaseError::fail(format!("generated input {input:?} is accepted: {error}"))
    })?;
    let expected: Timestamp = input.parse().map_err(|error| {
        TestCaseError::fail(format!("jiff accepts generated input {input:?}: {error}"))
    })?;
    prop_assert_eq!(value.timestamp(), expected, "instant for input {:?}", input);
}
