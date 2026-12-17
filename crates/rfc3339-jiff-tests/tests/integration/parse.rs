// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::helpers::{MAX_SECOND, instant_parts, kind_name};
use jiff::{Timestamp, tz::Offset};
use rfc3339_jiff::{Rfc3339Timestamp, fmt::DateTimeParser};

#[test]
fn accepted_inputs() {
    let cases: &[(&str, &str)] = &[
        ("2021-04-01T10:52:37Z", "2021-04-01T10:52:37Z"),
        ("2021-04-01T10:52:37-08:00", "2021-04-01T10:52:37-08:00"),
        ("2021-04-01t10:52:37z", "2021-04-01T10:52:37Z"),
        ("2021-04-01 10:52:37Z", "2021-04-01T10:52:37Z"),
        ("2021-04-01T10:52:37+00:00", "2021-04-01T10:52:37Z"),
        ("2021-04-01T10:52:37-00:00", "2021-04-01T10:52:37Z"),
        ("2021-04-01T10:52:37+23:59", "2021-04-01T10:52:37+23:59"),
        ("2021-04-01T10:52:37-23:59", "2021-04-01T10:52:37-23:59"),
        ("2021-04-01T10:52:37-00:30", "2021-04-01T10:52:37-00:30"),
        ("2021-04-01T10:52:37.1Z", "2021-04-01T10:52:37.1Z"),
        ("2021-04-01T10:52:37.000Z", "2021-04-01T10:52:37Z"),
        ("2021-04-01T10:52:37.123456Z", "2021-04-01T10:52:37.123456Z"),
        (
            "2021-04-01T10:52:37.123456789Z",
            "2021-04-01T10:52:37.123456789Z",
        ),
        (
            "2021-04-01T10:52:37.1234567891Z",
            "2021-04-01T10:52:37.123456789Z",
        ),
        (
            "2021-04-01T10:52:37.999999999999999-08:00",
            "2021-04-01T10:52:37.999999999-08:00",
        ),
        ("2016-12-31T23:59:60Z", "2016-12-31T23:59:59Z"),
        ("2016-12-31T23:59:60.5Z", "2016-12-31T23:59:59.5Z"),
        (
            "2016-12-31T23:59:60.25-08:00",
            "2016-12-31T23:59:59.25-08:00",
        ),
        ("2021-04-01T10:52:60+05:30", "2021-04-01T10:52:59+05:30"),
        ("2024-02-29T00:00:00Z", "2024-02-29T00:00:00Z"),
        ("2000-02-29T00:00:00Z", "2000-02-29T00:00:00Z"),
        ("0000-02-29T00:00:00Z", "0000-02-29T00:00:00Z"),
        ("0000-01-01T00:00:00Z", "0000-01-01T00:00:00Z"),
        ("0000-01-01T00:00:00+23:59", "0000-01-01T00:00:00+23:59"),
        ("9999-12-30T22:00:00Z", "9999-12-30T22:00:00Z"),
        (
            "9999-12-30T22:00:00.999999999Z",
            "9999-12-30T22:00:00.999999999Z",
        ),
        (
            "9999-12-30T22:00:00.9999999999Z",
            "9999-12-30T22:00:00.999999999Z",
        ),
        (
            "9999-12-30T21:59:60.999999999Z",
            "9999-12-30T21:59:59.999999999Z",
        ),
        ("9999-12-31T21:59:00+23:59", "9999-12-31T21:59:00+23:59"),
        ("9999-12-29T22:01:00-23:59", "9999-12-29T22:01:00-23:59"),
    ];

    for &(input, expected) in cases {
        let timestamp = input
            .parse::<Rfc3339Timestamp>()
            .unwrap_or_else(|error| panic!("{input:?} is accepted: {error}"));
        assert_eq!(timestamp.to_string(), expected, "for input {input:?}");
    }
}

/// Tests forms that jiff's own ISO 8601 parser accepts but RFC 3339 doesn't,
/// plus the documented differences from chrono.
#[test]
fn rejected_inputs() {
    let cases: &[(&str, &str)] = &[
        ("2021-04-01T10:52:37,123Z", "malformed"),
        ("2021-04-01T10:52:37-0800", "malformed"),
        ("2021-04-01T10:52:37-08", "malformed"),
        ("2021-04-01T10:52:37+05:30:00", "malformed"),
        ("2021-04-01T10:52:37+05:30:15.5", "malformed"),
        ("2021-04-01T10:52Z", "malformed"),
        ("2021-04-01T10Z", "malformed"),
        ("20210401T105237Z", "malformed"),
        ("2021-04-01T105237Z", "malformed"),
        ("+002021-04-01T10:52:37Z", "malformed"),
        ("-000001-01-01T00:00:00Z", "malformed"),
        ("2021-04-01T10:52:37Z[UTC]", "malformed"),
        (
            "2021-04-01T10:52:37-08:00[America/Los_Angeles]",
            "malformed",
        ),
        ("2021-04-01T10:52:37Z[u-ca=iso8601]", "malformed"),
        ("2021-04-01T10:52:37\u{2212}08:00", "malformed"),
        (" 2021-04-01T10:52:37Z", "malformed"),
        ("2021-04-01T10:52:37Z ", "malformed"),
        ("2021-04-01T10:52:37 Z", "malformed"),
        ("2021-04-01T10:52:37.Z", "malformed"),
        ("", "malformed"),
        ("2021-04-01", "missing-time"),
        ("2021-04-01T10:52:37", "missing-offset"),
        ("2021-04-01T10:52:37.5", "missing-offset"),
        ("2021-02-29T10:52:37Z", "invalid-day"),
        ("2021-04-01T24:00:00Z", "invalid-hour"),
        ("2021-04-01T10:52:37+24:00", "invalid-offset-hours"),
        ("9999-12-31T23:59:59Z", "after-maximum"),
        ("9999-12-30T22:00:01Z", "after-maximum"),
        ("9999-12-30T22:00:60Z", "after-maximum"),
        ("9999-12-31T21:59:01+23:59", "after-maximum"),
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
        assert_eq!(error.input(), input);
    }
}

#[test]
fn max_second_matches_jiff() {
    assert_eq!(instant_parts(Timestamp::MAX), (MAX_SECOND, 999_999_999));
}

#[test]
fn parse_zoned_datetime_uses_a_fixed_offset() {
    let parser = DateTimeParser::new();
    let zdt = parser
        .parse_zoned_datetime("2021-04-01T10:52:37-08:00")
        .expect("input is valid");
    assert_eq!(
        zdt.offset(),
        Offset::from_seconds(-8 * 3600).expect("valid offset")
    );
    assert_eq!(zdt.time_zone().iana_name(), None);
    assert_eq!(
        zdt.timestamp(),
        "2021-04-01T18:52:37Z"
            .parse::<Rfc3339Timestamp>()
            .expect("valid")
            .timestamp()
    );

    let error = parser
        .parse_zoned_datetime("2021-04-01")
        .expect_err("input is rejected");
    assert_eq!(kind_name(error.kind()), "missing-time");
}
