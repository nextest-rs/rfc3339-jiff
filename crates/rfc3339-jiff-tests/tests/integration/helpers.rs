// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use jiff::{Timestamp, tz::Offset};
use rfc3339_jiff::{ParseErrorKind, RangeError, Rfc3339Timestamp};

// `9999-12-30T22:00:00.999999999Z` in whole seconds.
pub(crate) const MAX_SECOND: i64 = 253_402_207_200;

pub(crate) fn timestamp(
    second: i64,
    nanosecond: i32,
    offset_seconds: i32,
) -> Result<Rfc3339Timestamp, RangeError> {
    let timestamp = Timestamp::new(second, nanosecond).expect("instant is within jiff's range");
    let offset = Offset::from_seconds(offset_seconds).expect("offset is within jiff's range");
    Rfc3339Timestamp::new(timestamp, offset)
}

// Tests can't build the expected `ParseErrorKind` values, because their
// constructors are private to the crate, so tests specify these strings
// instead.
pub(crate) fn kind_name(kind: &ParseErrorKind) -> &'static str {
    match kind {
        ParseErrorKind::Malformed(_) => "malformed",
        ParseErrorKind::MissingTime => "missing-time",
        ParseErrorKind::MissingOffset => "missing-offset",
        ParseErrorKind::InvalidField(invalid) => match invalid.field() {
            rfc3339_jiff::Field::Month => "invalid-month",
            rfc3339_jiff::Field::Day => "invalid-day",
            rfc3339_jiff::Field::Hour => "invalid-hour",
            rfc3339_jiff::Field::Minute => "invalid-minute",
            rfc3339_jiff::Field::Second => "invalid-second",
            rfc3339_jiff::Field::OffsetHours => "invalid-offset-hours",
            rfc3339_jiff::Field::OffsetMinutes => "invalid-offset-minutes",
            _ => "invalid-unknown-field",
        },
        ParseErrorKind::AfterMaximum => "after-maximum",
        _ => "unknown",
    }
}

/// Returns the instant as (Unix seconds, nanoseconds 0..1e9).
///
/// This is the shape chrono reports, and is used to compare values without
/// going through this crate's constructors.
pub(crate) fn instant_parts(timestamp: Timestamp) -> (i64, u32) {
    let nanos = timestamp.as_nanosecond();
    let second = i64::try_from(nanos.div_euclid(1_000_000_000)).expect("seconds fit in i64");
    let subsec = u32::try_from(nanos.rem_euclid(1_000_000_000)).expect("remainder fits in u32");
    (second, subsec)
}

pub(crate) fn describe_range_error(error: &RangeError) -> String {
    match error {
        RangeError::OffsetNotWholeMinutes { offset, .. } => {
            format!("offset-not-whole-minutes({})", offset.seconds())
        }
        RangeError::OffsetOutOfRange { offset, .. } => {
            format!("offset-out-of-range({})", offset.seconds())
        }
        RangeError::YearOutOfRange { year, .. } => format!("year-out-of-range({year})"),
        _ => "unknown".to_owned(),
    }
}
