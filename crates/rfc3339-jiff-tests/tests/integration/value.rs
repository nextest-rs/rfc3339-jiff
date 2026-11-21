// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::helpers::{describe_range_error, timestamp};
use jiff::{
    Timestamp, ZonedDateTime,
    tz::{Offset, TimeZone},
};
use proptest::prelude::*;
use rfc3339_jiff::Rfc3339Timestamp;
use std::collections::HashSet;
use test_strategy::proptest;

type NewCase = (
    // Unix seconds.
    i64,
    // Offset seconds.
    i32,
    // None if `new` accepts this case, or the description and message for the
    // `RangeError`.
    Option<(&'static str, &'static str)>,
);

#[test]
fn new_checks_the_invariants() {
    let year_zero = -62_167_219_200;
    let cases: &[NewCase] = &[
        (1_617_299_557, 23 * 3600 + 59 * 60, None),
        (1_617_299_557, -(23 * 3600 + 59 * 60), None),
        (
            1_617_299_557,
            -(4 * 3600 + 56 * 60 + 2),
            Some((
                "offset-not-whole-minutes(-17762)",
                "offset -04:56:02 has a seconds part, but an RFC 3339 offset has only hours and \
                 minutes; round the offset to a whole minute, or convert the value to UTC",
            )),
        ),
        (
            1_617_299_557,
            -1,
            Some((
                "offset-not-whole-minutes(-1)",
                "offset -00:00:01 has a seconds part, but an RFC 3339 offset has only hours and \
                 minutes; round the offset to a whole minute, or convert the value to UTC",
            )),
        ),
        (
            1_617_299_557,
            24 * 3600,
            Some((
                "offset-out-of-range(86400)",
                "offset +24:00 is not between -23:59 and +23:59, which is the range of an RFC \
                 3339 offset; convert the value to an offset in that range, such as UTC",
            )),
        ),
        (
            1_617_299_557,
            -25 * 3600,
            Some((
                "offset-out-of-range(-90000)",
                "offset -25:00 is not between -23:59 and +23:59, which is the range of an RFC \
                 3339 offset; convert the value to an offset in that range, such as UTC",
            )),
        ),
        (year_zero, 0, None),
        (year_zero, 60, None),
        (
            year_zero,
            -60,
            Some((
                "year-out-of-range(-1)",
                "year -1 (in the value's own offset) is not between 0 and 9999, which is the \
                 range of an RFC 3339 year",
            )),
        ),
    ];

    for &(second, offset_seconds, expected) in cases {
        let actual = timestamp(second, 0, offset_seconds);
        match (actual, expected) {
            (Ok(_), None) => {}
            (Err(error), Some((description, message))) => {
                assert_eq!(
                    describe_range_error(&error),
                    description,
                    "for {second} at {offset_seconds}"
                );
                assert_eq!(error.to_string(), message);
            }
            (actual, expected) => {
                panic!("for {second} at {offset_seconds}: got {actual:?}, expected {expected:?}")
            }
        }
    }
}

#[test]
fn new_reports_the_offset_range_first() {
    let error = timestamp(0, 0, 25 * 3600 + 1).expect_err("offset is invalid twice over");
    assert_eq!(describe_range_error(&error), "offset-out-of-range(90001)");
    assert_eq!(
        error.to_string(),
        "offset +25:00:01 is not between -23:59 and +23:59, which is the range of an RFC 3339 \
         offset; convert the value to an offset in that range, such as UTC",
    );

    let error = Rfc3339Timestamp::new(Timestamp::UNIX_EPOCH, Offset::MAX)
        .expect_err("jiff's largest offset is invalid twice over");
    assert_eq!(describe_range_error(&error), "offset-out-of-range(93599)");
}

#[test]
fn timestamp_max_is_valid_in_every_offset() {
    for offset_seconds in [-(23 * 3600 + 59 * 60), 0, 23 * 3600 + 59 * 60] {
        Rfc3339Timestamp::new(
            Timestamp::MAX,
            Offset::from_seconds(offset_seconds).expect("offset is within jiff's range"),
        )
        .unwrap_or_else(|error| panic!("Timestamp::MAX at {offset_seconds}: {error}"));
    }
}

#[test]
fn equality_hash_and_order() {
    let utc = "2024-12-19T22:22:33Z"
        .parse::<Rfc3339Timestamp>()
        .expect("valid");
    let pacific = "2024-12-19T14:22:33-08:00"
        .parse::<Rfc3339Timestamp>()
        .expect("valid");
    let later_pacific = "2024-12-19T14:22:34-08:00"
        .parse::<Rfc3339Timestamp>()
        .expect("valid");

    assert_eq!(utc.timestamp(), pacific.timestamp());
    assert_ne!(
        utc, pacific,
        "same instant, different offsets are not equal"
    );
    assert!(pacific < utc, "same instant orders by offset");
    assert!(
        utc < later_pacific,
        "instants order first, whatever the offset"
    );

    let set: HashSet<_> = [utc, pacific, utc].into_iter().collect();
    assert_eq!(set.len(), 2);
}

#[test]
fn conversions() {
    let value = "2021-04-01T10:52:37.5-08:00"
        .parse::<Rfc3339Timestamp>()
        .expect("valid");

    let zdt: ZonedDateTime = value.into();
    assert_eq!(zdt.timestamp(), value.timestamp());
    assert_eq!(zdt.offset(), value.offset());
    assert_eq!(Rfc3339Timestamp::try_from(&zdt), Ok(value));
    assert_eq!(Rfc3339Timestamp::try_from(zdt), Ok(value));

    let instant: Timestamp = value.into();
    assert_eq!(instant, value.timestamp());
    assert_eq!(value.datetime().to_string(), "2021-04-01T10:52:37.5");

    let lmt =
        Offset::from_seconds(-(4 * 3600 + 56 * 60 + 2)).expect("offset is within jiff's range");
    let zdt = Timestamp::UNIX_EPOCH.to_zoned_datetime(TimeZone::fixed(lmt));
    let error = Rfc3339Timestamp::try_from(&zdt).expect_err("the offset has a seconds part");
    assert_eq!(
        describe_range_error(&error),
        "offset-not-whole-minutes(-17762)"
    );
}

#[proptest(cases = 4096)]
fn arbitrary_values_are_valid(value: Rfc3339Timestamp) {
    prop_assert_eq!(
        Rfc3339Timestamp::new(value.timestamp(), value.offset()),
        Ok(value)
    );
    let year = value.datetime().year();
    prop_assert!((0..=9999).contains(&year));
}
