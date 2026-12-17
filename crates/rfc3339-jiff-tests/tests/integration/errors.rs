// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::helpers::kind_name;
use rfc3339_jiff::{Field, ParseErrorKind, Rfc3339Timestamp};
use std::{error::Error as _, ops::RangeInclusive};

fn full_message(input: &str, reason: &str) -> String {
    format!("invalid RFC 3339 timestamp {input:?}: {reason}")
}

#[test]
fn malformed_messages() {
    let cases: &[(&str, usize, &str)] = &[
        (
            "21-04-01T10:52:37Z",
            2,
            "expected a digit of the year at byte offset 2, found '-'",
        ),
        (
            "20210401T105237Z",
            4,
            "expected `-` between the year, month and day at byte offset 4, found '0'",
        ),
        (
            "2021-4-01T10:52:37Z",
            6,
            "expected a digit of the month at byte offset 6, found '-'",
        ),
        (
            "2021-04-1T10:52:37Z",
            9,
            "expected a digit of the day at byte offset 9, found 'T'",
        ),
        (
            "2021-04-01_10:52:37Z",
            10,
            "expected `T`, `t` or a space between the date and the time at byte offset 10, \
             found '_'",
        ),
        (
            "2021-04-01T",
            11,
            "expected a digit of the hour at byte offset 11, but the input ended",
        ),
        (
            "2021-04-01T10:52Z",
            16,
            "expected `:` between the hour, minute and second at byte offset 16, found 'Z'",
        ),
        (
            "2021-04-01T10:5",
            15,
            "expected a digit of the minute at byte offset 15, but the input ended",
        ),
        (
            "2021-04-01T10:52:3Z",
            18,
            "expected a digit of the second at byte offset 18, found 'Z'",
        ),
        (
            "2021-04-01T10:52:37,5Z",
            19,
            "expected `.` or a UTC offset (`Z`, `+HH:MM` or `-HH:MM`) after the seconds at byte \
             offset 19, found ','",
        ),
        (
            "2021-04-01T10:52:37.Z",
            20,
            "expected a digit after the `.` at byte offset 20, found 'Z'",
        ),
        (
            "2021-04-01T10:52:37.5 Z",
            21,
            "expected another digit or a UTC offset (`Z`, `+HH:MM` or `-HH:MM`) at byte offset \
             21, found ' '",
        ),
        (
            "2021-04-01T10:52:37+8:00",
            21,
            "expected a digit of the offset's hours at byte offset 21, found ':'",
        ),
        (
            "2021-04-01T10:52:37-0800",
            22,
            "expected `:` between the offset's hours and minutes at byte offset 22, found '0'",
        ),
        (
            "2021-04-01T10:52:37-08:0",
            24,
            "expected a digit of the offset's minutes at byte offset 24, but the input ended",
        ),
        (
            "2021-04-01T10:52:37Z[UTC]",
            20,
            "expected the end of the timestamp at byte offset 20, found '['",
        ),
    ];

    for &(input, byte_offset, reason) in cases {
        let error = input
            .parse::<Rfc3339Timestamp>()
            .expect_err("input is rejected");
        let ParseErrorKind::Malformed(malformed) = error.kind() else {
            panic!("for {input:?}, expected a malformed error, got {error}");
        };
        assert_eq!(malformed.byte_offset(), byte_offset, "for input {input:?}");
        assert_eq!(
            error.to_string(),
            full_message(input, reason),
            "for input {input:?}"
        );
    }
}

#[test]
fn found_char_messages() {
    let cases: &[(&str, &str)] = &[
        (
            "2021\u{2010}04-01T10:52:37Z",
            "expected `-` between the year, month and day at byte offset 4, found '\u{2010}' \
             (U+2010)",
        ),
        (
            "2021-04-01\n10:52:37Z",
            "expected `T`, `t` or a space between the date and the time at byte offset 10, \
             found '\\n' (U+000A)",
        ),
        (
            "2021-04-01\t10:52:37Z",
            "expected `T`, `t` or a space between the date and the time at byte offset 10, \
             found '\\t' (U+0009)",
        ),
        (
            "\n2021-04-01T10:52:37Z",
            "expected a digit of the year at byte offset 0, found '\\n' (U+000A)",
        ),
        (
            "2021-04-01T10:52:37Z\n",
            "expected the end of the timestamp at byte offset 20, found '\\n' (U+000A)",
        ),
        (
            "2021-04-01T10:52:37Z\r\n",
            "expected the end of the timestamp at byte offset 20, found '\\r' (U+000D)",
        ),
        (
            "2021-04-01T10:52:37Z\t",
            "expected the end of the timestamp at byte offset 20, found '\\t' (U+0009)",
        ),
        (
            "2021-04-01T10:52:37Z\0",
            "expected the end of the timestamp at byte offset 20, found '\\0' (U+0000)",
        ),
        (
            "2021-04-01T10:52:37Z\u{1F600}",
            "expected the end of the timestamp at byte offset 20, found '\u{1F600}' (U+1F600)",
        ),
        (
            "2021-04-01T10:52:37\u{2212}08:00",
            "expected `.` or a UTC offset (`Z`, `+HH:MM` or `-HH:MM`) after the seconds at byte \
             offset 19, found '\u{2212}' (U+2212); use the ASCII `-` for a negative offset",
        ),
        (
            "2021-04-01T10:52:37.5\u{2212}08:00",
            "expected another digit or a UTC offset (`Z`, `+HH:MM` or `-HH:MM`) at byte offset \
             21, found '\u{2212}' (U+2212); use the ASCII `-` for a negative offset",
        ),
        (
            "2021\u{2212}04-01T10:52:37Z",
            "expected `-` between the year, month and day at byte offset 4, found '\u{2212}' \
             (U+2212)",
        ),
    ];

    for &(input, reason) in cases {
        let error = input
            .parse::<Rfc3339Timestamp>()
            .expect_err("input is rejected");
        let message = error.to_string();
        assert!(
            message.ends_with(&format!(": {reason}")),
            "for input {input:?}, message was {message:?}"
        );
    }
}

type InvalidFieldCase = (
    // The input.
    &'static str,
    // The field that's invalid.
    Field,
    // The value that's invalid.
    u8,
    // The valid range for this value.
    RangeInclusive<u8>,
    // The error message.
    &'static str,
);

#[test]
fn invalid_field_messages() {
    let cases: &[InvalidFieldCase] = &[
        (
            "2021-13-01T10:52:37Z",
            Field::Month,
            13,
            1..=12,
            "month 13 is not between 1 and 12",
        ),
        (
            "2021-00-01T10:52:37Z",
            Field::Month,
            0,
            1..=12,
            "month 0 is not between 1 and 12",
        ),
        (
            "2021-02-29T10:52:37Z",
            Field::Day,
            29,
            1..=28,
            "day 29 is not between 1 and 28 (2021-02 has 28 days)",
        ),
        (
            "2024-04-31T10:52:37Z",
            Field::Day,
            31,
            1..=30,
            "day 31 is not between 1 and 30 (2024-04 has 30 days)",
        ),
        (
            "0100-02-29T10:52:37Z",
            Field::Day,
            29,
            1..=28,
            "day 29 is not between 1 and 28 (0100-02 has 28 days)",
        ),
        (
            "2021-04-01T24:00:00Z",
            Field::Hour,
            24,
            0..=23,
            "hour 24 is not between 0 and 23",
        ),
        (
            "2021-04-01T10:60:00Z",
            Field::Minute,
            60,
            0..=59,
            "minute 60 is not between 0 and 59",
        ),
        (
            "2021-04-01T10:52:61Z",
            Field::Second,
            61,
            0..=60,
            "second 61 is not between 0 and 60 (60 is accepted as a leap second)",
        ),
        (
            "2021-04-01T10:52:37+24:00",
            Field::OffsetHours,
            24,
            0..=23,
            "offset hours 24 is not between 0 and 23",
        ),
        (
            "2021-04-01T10:52:37+99:00",
            Field::OffsetHours,
            99,
            0..=23,
            "offset hours 99 is not between 0 and 23",
        ),
        (
            "2021-04-01T10:52:37+05:60",
            Field::OffsetMinutes,
            60,
            0..=59,
            "offset minutes 60 is not between 0 and 59",
        ),
    ];

    for (input, field, value, valid_range, reason) in cases {
        let error = input
            .parse::<Rfc3339Timestamp>()
            .expect_err("input is rejected");
        let ParseErrorKind::InvalidField(invalid) = error.kind() else {
            panic!("for {input:?}, expected an invalid field, got {error}");
        };
        assert_eq!(invalid.field(), *field, "for input {input:?}");
        assert_eq!(invalid.value(), *value, "for input {input:?}");
        assert_eq!(
            invalid.valid_range(),
            valid_range.clone(),
            "for input {input:?}"
        );
        assert_eq!(
            error.to_string(),
            full_message(input, reason),
            "for input {input:?}"
        );
    }
}

#[test]
fn messages_without_detail() {
    let cases: &[(&str, &str)] = &[
        (
            "2021-04-01",
            "the date is not followed by a time; RFC 3339 needs a date, a time and a UTC \
             offset, as in `2021-04-01T10:52:37Z`",
        ),
        (
            "2021-04-01T10:52:37",
            "the time is not followed by a UTC offset; add `Z` if the time is in UTC, or an \
             offset such as `-08:00`",
        ),
        (
            "9999-12-31T23:59:59Z",
            "the instant is later than 9999-12-30T22:00:00.999999999Z, the latest instant \
             that jiff can represent",
        ),
    ];

    for &(input, reason) in cases {
        let error = input
            .parse::<Rfc3339Timestamp>()
            .expect_err("input is rejected");
        assert_eq!(error.to_string(), full_message(input, reason));
        assert!(
            error.source().is_none(),
            "the reason is in Display, not source()"
        );
    }
}

#[test]
fn long_inputs_are_shortened() {
    let exactly_64 = "x".repeat(64);
    let error = exactly_64
        .parse::<Rfc3339Timestamp>()
        .expect_err("input is rejected");
    assert!(
        error
            .to_string()
            .starts_with(&format!("invalid RFC 3339 timestamp \"{exactly_64}\": ")),
        "64 chars are shown in full: {error}"
    );

    let chars_65 = "x".repeat(65);
    let error = chars_65
        .parse::<Rfc3339Timestamp>()
        .expect_err("input is rejected");
    assert!(
        error.to_string().starts_with(&format!(
            "invalid RFC 3339 timestamp \"{}...\" (65 bytes): ",
            "x".repeat(64)
        )),
        "65 chars are shortened: {error}"
    );
    assert_eq!(error.input(), chars_65, "input() returns the whole string");

    let multi_byte = "\u{e9}".repeat(70);
    let error = multi_byte
        .parse::<Rfc3339Timestamp>()
        .expect_err("input is rejected");
    assert!(
        error.to_string().starts_with(&format!(
            "invalid RFC 3339 timestamp \"{}...\" (140 bytes): ",
            "\u{e9}".repeat(64)
        )),
        "the cut counts chars, not bytes: {error}"
    );

    let quotes = "\"".repeat(100);
    let error = quotes
        .parse::<Rfc3339Timestamp>()
        .expect_err("input is rejected");
    assert!(
        error.to_string().starts_with(&format!(
            "invalid RFC 3339 timestamp \"{}...\" (100 bytes): ",
            "\\\"".repeat(64)
        )),
        "shown chars are escaped after shortening: {error}"
    );

    let long_fraction = format!("2021-04-01T10:52:37.{}X", "1".repeat(60));
    let error = long_fraction
        .parse::<Rfc3339Timestamp>()
        .expect_err("input is rejected");
    let ParseErrorKind::Malformed(malformed) = error.kind() else {
        panic!("expected a malformed error, got {error}");
    };
    assert_eq!(malformed.byte_offset(), 80);
    assert!(
        error.to_string().contains("(81 bytes)"),
        "the length is shown when the offset points past the shown part: {error}"
    );
}

#[test]
fn error_precedence() {
    let cases: &[(&str, &str)] = &[
        ("2021-13-01", "missing-time"),
        ("2021-02-30T10:52:37", "missing-offset"),
        ("1234-56-78901", "malformed"),
        ("2021-13-45T25:00:00Z", "invalid-month"),
        ("2021-02-29T24:00:00+24:00", "invalid-day"),
        ("2021-04-01T24:60:61+24:60", "invalid-hour"),
        ("2021-04-01T10:60:61+24:60", "invalid-minute"),
        ("9999-12-31T23:59:60+24:00", "invalid-offset-hours"),
    ];

    for &(input, expected_kind) in cases {
        let error = input
            .parse::<Rfc3339Timestamp>()
            .expect_err("input is rejected");
        assert_eq!(
            kind_name(error.kind()),
            expected_kind,
            "for input {input:?}: {error}"
        );
    }
}

#[test]
fn errors_compare_by_input_and_kind() {
    let error = "2021-04-01T10:52Z"
        .parse::<Rfc3339Timestamp>()
        .expect_err("input is rejected");
    let same_input = "2021-04-01T10:52Z"
        .parse::<Rfc3339Timestamp>()
        .expect_err("input is rejected");
    let other_input = "2021-04-01T10:53Z"
        .parse::<Rfc3339Timestamp>()
        .expect_err("input is rejected");
    assert_eq!(error, same_input);
    assert_eq!(
        error.kind(),
        other_input.kind(),
        "both fail at the same position"
    );
    assert_ne!(error, other_input, "the input is part of the error");

    let missing_time = "2021-04-01"
        .parse::<Rfc3339Timestamp>()
        .expect_err("input is rejected");
    assert_eq!(missing_time.kind(), &ParseErrorKind::MissingTime);
}
