// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Tests for every possible value of every field.

use crate::helpers::kind_name;
use chrono::NaiveDate;
use rfc3339_jiff::{ParseErrorKind, Rfc3339Timestamp};
use std::fmt::Write as _;

const TWO_DIGIT_SCAN_YEARS: [i32; 8] = [0, 1, 4, 100, 400, 1900, 2000, 2024];

#[test]
fn every_date() {
    let mut input = String::new();
    for year in 0..=9999i32 {
        let (max_month, max_day) = if TWO_DIGIT_SCAN_YEARS.contains(&year) {
            (99, 99)
        } else {
            (13, 32)
        };
        for month in 0..=max_month {
            for day in 0..=max_day {
                input.clear();
                write!(input, "{year:04}-{month:02}-{day:02}T00:00:00+23:59")
                    .expect("writing to a String succeeds");
                let expected = NaiveDate::from_ymd_opt(year, month, day);
                match (input.parse::<Rfc3339Timestamp>(), expected) {
                    (Ok(value), Some(_)) => {
                        let date = value.datetime().date();
                        assert_eq!(
                            (i32::from(date.year()), date.month(), date.day()),
                            (year, month as i8, day as i8),
                            "for {input}"
                        );
                    }
                    (Err(error), None) => {
                        let ParseErrorKind::InvalidField(invalid) = error.kind() else {
                            panic!("for {input}, expected an invalid field, got {error}");
                        };
                        if (1..=12).contains(&month) {
                            let days_in_month = (28..=31)
                                .rev()
                                .find(|&last| NaiveDate::from_ymd_opt(year, month, last).is_some())
                                .expect("every month has 28 to 31 days");
                            assert_eq!(kind_name(error.kind()), "invalid-day", "for {input}");
                            assert_eq!(u32::from(invalid.value()), day, "for {input}");
                            assert_eq!(
                                invalid.valid_range(),
                                1..=days_in_month as u8,
                                "for {input}"
                            );
                        } else {
                            assert_eq!(kind_name(error.kind()), "invalid-month", "for {input}");
                            assert_eq!(u32::from(invalid.value()), month, "for {input}");
                            assert_eq!(invalid.valid_range(), 1..=12, "for {input}");
                        }
                    }
                    (actual, expected) => {
                        panic!("for {input}: parsed as {actual:?}, chrono says {expected:?}")
                    }
                }
            }
        }
    }
}

#[test]
fn every_time() {
    let mut input = String::new();
    for hour in 0..=99u8 {
        for minute in 0..=99u8 {
            for second in 0..=99u8 {
                input.clear();
                write!(input, "2021-04-01T{hour:02}:{minute:02}:{second:02}Z")
                    .expect("writing to a String succeeds");
                let result = input.parse::<Rfc3339Timestamp>();
                if hour <= 23 && minute <= 59 && second <= 60 {
                    let value =
                        result.unwrap_or_else(|error| panic!("{input} is accepted: {error}"));
                    let time = value.datetime().time();
                    assert_eq!(
                        (time.hour(), time.minute(), time.second()),
                        (hour as i8, minute as i8, second.min(59) as i8),
                        "for {input}"
                    );
                } else {
                    let error = result.expect_err("input is rejected");
                    let expected_kind = if hour > 23 {
                        "invalid-hour"
                    } else if minute > 59 {
                        "invalid-minute"
                    } else {
                        "invalid-second"
                    };
                    assert_eq!(kind_name(error.kind()), expected_kind, "for {input}");
                }
            }
        }
    }
}

#[test]
fn every_offset() {
    let mut input = String::new();
    for sign in ['+', '-'] {
        for hours in 0..=99u8 {
            for minutes in 0..=99u8 {
                input.clear();
                write!(input, "2021-04-01T12:00:00{sign}{hours:02}:{minutes:02}")
                    .expect("writing to a String succeeds");
                let result = input.parse::<Rfc3339Timestamp>();
                if hours <= 23 && minutes <= 59 {
                    let value =
                        result.unwrap_or_else(|error| panic!("{input} is accepted: {error}"));
                    let magnitude = i32::from(hours) * 3600 + i32::from(minutes) * 60;
                    let expected = if sign == '-' { -magnitude } else { magnitude };
                    assert_eq!(value.offset().seconds(), expected, "for {input}");
                } else {
                    let error = result.expect_err("input is rejected");
                    let ParseErrorKind::InvalidField(invalid) = error.kind() else {
                        panic!("for {input}, expected an invalid field, got {error}");
                    };
                    let expected_kind = if hours > 23 {
                        "invalid-offset-hours"
                    } else {
                        "invalid-offset-minutes"
                    };
                    assert_eq!(kind_name(error.kind()), expected_kind, "for {input}");
                    let expected_value = if hours > 23 { hours } else { minutes };
                    assert_eq!(invalid.value(), expected_value, "for {input}");
                }
            }
        }
    }
}
