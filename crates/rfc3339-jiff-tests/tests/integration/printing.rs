// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::helpers::timestamp;
use proptest::prelude::*;
use rfc3339_jiff::{
    Rfc3339Timestamp,
    fmt::{DateTimePrinter, Precision, ZeroOffset},
};
use test_strategy::proptest;

#[test]
fn display_and_printer_configurations() {
    let cases: &[(
        // Seconds.
        i64,
        // Nanoseconds.
        i32,
        // Offset seconds.
        i32,
        // Output for:
        //
        // * `Precision::Auto` with `Z` (default/Display)
        // * `Precision::Auto` with `+00:00`
        // * `Precision::Fixed(3)` with `Z`
        // * `Precision::Fixed(3)` with `+00:00`
        [&str; 4],
    )] = &[
        (
            1_617_299_557,
            0,
            0,
            [
                "2021-04-01T17:52:37Z",
                "2021-04-01T17:52:37+00:00",
                "2021-04-01T17:52:37.000Z",
                "2021-04-01T17:52:37.000+00:00",
            ],
        ),
        (
            1_617_299_557,
            0,
            -8 * 3600,
            [
                "2021-04-01T09:52:37-08:00",
                "2021-04-01T09:52:37-08:00",
                "2021-04-01T09:52:37.000-08:00",
                "2021-04-01T09:52:37.000-08:00",
            ],
        ),
        (
            1_617_299_557,
            123_000_000,
            0,
            [
                "2021-04-01T17:52:37.123Z",
                "2021-04-01T17:52:37.123+00:00",
                "2021-04-01T17:52:37.123Z",
                "2021-04-01T17:52:37.123+00:00",
            ],
        ),
        (
            1_617_299_557,
            123_456_000,
            5 * 3600 + 30 * 60,
            [
                "2021-04-01T23:22:37.123456+05:30",
                "2021-04-01T23:22:37.123456+05:30",
                "2021-04-01T23:22:37.123+05:30",
                "2021-04-01T23:22:37.123+05:30",
            ],
        ),
        (
            1_617_299_557,
            999_999_999,
            3600,
            [
                "2021-04-01T18:52:37.999999999+01:00",
                "2021-04-01T18:52:37.999999999+01:00",
                "2021-04-01T18:52:37.999+01:00",
                "2021-04-01T18:52:37.999+01:00",
            ],
        ),
        (
            1_617_299_557,
            1,
            -30 * 60,
            [
                "2021-04-01T17:22:37.000000001-00:30",
                "2021-04-01T17:22:37.000000001-00:30",
                "2021-04-01T17:22:37.000-00:30",
                "2021-04-01T17:22:37.000-00:30",
            ],
        ),
        (
            -1,
            500_000_000,
            0,
            [
                "1969-12-31T23:59:59.5Z",
                "1969-12-31T23:59:59.5+00:00",
                "1969-12-31T23:59:59.500Z",
                "1969-12-31T23:59:59.500+00:00",
            ],
        ),
        (
            -62_167_219_200,
            0,
            0,
            [
                "0000-01-01T00:00:00Z",
                "0000-01-01T00:00:00+00:00",
                "0000-01-01T00:00:00.000Z",
                "0000-01-01T00:00:00.000+00:00",
            ],
        ),
    ];

    let printers = [
        DateTimePrinter::new(),
        DateTimePrinter::new().zero_offset(ZeroOffset::Numeric),
        DateTimePrinter::new().precision(Precision::Fixed(3)),
        DateTimePrinter::new()
            .precision(Precision::Fixed(3))
            .zero_offset(ZeroOffset::Numeric),
    ];

    for &(second, nanosecond, offset_seconds, expected) in cases {
        let value = timestamp(second, nanosecond, offset_seconds).expect("value is valid");
        assert_eq!(
            value.to_string(),
            expected[0],
            "Display for {second}.{nanosecond}"
        );
        for (printer, expected) in printers.iter().zip(expected) {
            assert_eq!(
                printer.rfc3339_timestamp_to_string(&value),
                expected,
                "printer {printer:?} for {second}.{nanosecond} at {offset_seconds}"
            );
        }
    }
}

#[test]
fn display_precision_matches_jiff() {
    let cases: &[(&str, usize, &str)] = &[
        ("2024-12-19T22:22:33.999999999Z", 0, "2024-12-19T22:22:33Z"),
        (
            "2024-12-19T22:22:33.999999999Z",
            1,
            "2024-12-19T22:22:33.9Z",
        ),
        (
            "2024-12-19T22:22:33.999999999Z",
            3,
            "2024-12-19T22:22:33.999Z",
        ),
        (
            "2024-12-19T22:22:33.999999999Z",
            9,
            "2024-12-19T22:22:33.999999999Z",
        ),
        (
            "2024-12-19T22:22:33.999999999Z",
            300,
            "2024-12-19T22:22:33.999999999Z",
        ),
        (
            "2024-12-19T14:22:33.25-08:00",
            1,
            "2024-12-19T14:22:33.2-08:00",
        ),
        (
            "2024-12-19T14:22:33.25-08:00",
            6,
            "2024-12-19T14:22:33.250000-08:00",
        ),
        ("2024-12-19T22:22:33Z", 3, "2024-12-19T22:22:33.000Z"),
    ];
    for &(input, precision, expected) in cases {
        let value: Rfc3339Timestamp = input.parse().expect("input is valid");
        assert_eq!(
            format!("{value:.precision$}"),
            expected,
            "for {input:?} with precision {precision}"
        );
        assert_eq!(
            format!("{value:.precision$?}"),
            expected,
            "Debug matches Display for {input:?} with precision {precision}"
        );
    }

    let value: Rfc3339Timestamp = "2024-12-19T14:22:33.25-08:00"
        .parse()
        .expect("input is valid");
    let plain = value.to_string();
    assert_eq!(plain, "2024-12-19T14:22:33.25-08:00");
    assert_eq!(format!("{value:>60}"), plain, "width is ignored");
    assert_eq!(format!("{value:<60}"), plain, "alignment is ignored");
    assert_eq!(format!("{value:#}"), plain, "the alternate flag is ignored");
    assert_eq!(format!("{value:?}"), plain, "Debug writes the Display text");
}

#[proptest(cases = 4096)]
fn display_matches_jiff_datetime(
    value: Rfc3339Timestamp,
    #[strategy(proptest::option::of(0usize..=12))] precision: Option<usize>,
) {
    let plain = value.to_string();
    let offset_suffix = if plain.ends_with('Z') {
        "Z"
    } else {
        &plain[plain.len() - "+00:00".len()..]
    };
    match precision {
        None => {
            let expected = format!("{}{offset_suffix}", value.datetime());
            prop_assert_eq!(format!("{value}"), expected.clone());
            prop_assert_eq!(format!("{value:?}"), expected);
        }
        Some(precision) => {
            let expected = format!("{:.precision$}{offset_suffix}", value.datetime());
            prop_assert_eq!(format!("{value:.precision$}"), expected.clone());
            prop_assert_eq!(format!("{value:.precision$?}"), expected);
        }
    }
}

#[proptest(cases = 4096)]
fn display_round_trips(value: Rfc3339Timestamp) {
    let output = value.to_string();
    prop_assert_eq!(output.parse::<Rfc3339Timestamp>().ok(), Some(value));
    prop_assert!(output.len() <= 35);
}

#[proptest(cases = 4096)]
fn millisecond_output_reads_back_truncated(value: Rfc3339Timestamp) {
    let printer = DateTimePrinter::new()
        .precision(Precision::Fixed(3))
        .zero_offset(ZeroOffset::Numeric);
    let parsed: Rfc3339Timestamp = printer
        .rfc3339_timestamp_to_string(&value)
        .parse()
        .expect("printer output parses");
    let datetime = value.datetime();
    let truncated = datetime
        .with()
        .subsec_nanosecond(datetime.subsec_nanosecond() / 1_000_000 * 1_000_000)
        .build()
        .expect("truncating keeps a valid datetime");
    prop_assert_eq!(parsed.datetime(), truncated);
    prop_assert_eq!(parsed.offset(), value.offset());
}

#[test]
fn longest_output() {
    let value: Rfc3339Timestamp = "9999-12-31T21:59:00.123456789+23:59"
        .parse()
        .expect("value is valid");
    let output = value.to_string();
    assert_eq!(output, "9999-12-31T21:59:00.123456789+23:59");
    assert_eq!(output.len(), 35);
}
