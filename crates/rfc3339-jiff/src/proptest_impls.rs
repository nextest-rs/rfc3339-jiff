// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::Rfc3339Timestamp;
use jiff::{Timestamp, tz::Offset};
use proptest::{
    arbitrary::Arbitrary,
    prop_oneof,
    strategy::{BoxedStrategy, Just, Strategy},
};

// This is `0000-01-01T00:00:00`, read as if it were UTC.
const MIN_LOCAL_SECOND: i64 = -62_167_219_200;
const SECONDS_PER_DAY: i64 = 86_400;

impl Arbitrary for Rfc3339Timestamp {
    type Parameters = ();
    type Strategy = BoxedStrategy<Self>;

    fn arbitrary_with(_args: Self::Parameters) -> Self::Strategy {
        let offset_minutes = prop_oneof![
            Just(0i32),
            Just(1),
            Just(-1),
            Just(1439),
            Just(-1439),
            (-95i32..=95).prop_map(|quarter_hours| quarter_hours * 15),
            -1439i32..=1439,
        ];
        offset_minutes
            .prop_flat_map(|offset_minutes| {
                let offset_seconds = offset_minutes * 60;
                // The latest local second depends on the offset, because the
                // instant (the local second minus the offset) can't be later
                // than `Timestamp::MAX`. Every nanosecond value is valid in
                // that last second, since `Timestamp::MAX` ends in
                // `.999999999`.
                let max_local_second = Timestamp::MAX.as_second() + i64::from(offset_seconds);
                // The exact earliest and latest seconds get a low weight.
                let local_second = prop_oneof![
                    1 => Just(MIN_LOCAL_SECOND),
                    1 => Just(max_local_second),
                    4 => MIN_LOCAL_SECOND..MIN_LOCAL_SECOND + 2 * SECONDS_PER_DAY,
                    4 => max_local_second - 2 * SECONDS_PER_DAY..=max_local_second,
                    4 => -2 * SECONDS_PER_DAY..2 * SECONDS_PER_DAY,
                    4 => MIN_LOCAL_SECOND..=max_local_second,
                ];
                // If we picked nanoseconds uniformly at random, they would
                // almost never end in zeros. Biasing toward whole milliseconds
                // and microseconds makes shorter fractions common, exercising
                // `Precision::Auto` and the 3- and 6-digit cases in
                // `Precision::AutoSi`. It also matches what real clocks
                // produce.
                let nanosecond = prop_oneof![
                    Just(0i32),
                    Just(999_999_999),
                    (0i32..1_000).prop_map(|millis| millis * 1_000_000),
                    (0i32..1_000_000).prop_map(|micros| micros * 1_000),
                    0i32..1_000_000_000,
                ];
                (Just(offset_seconds), local_second, nanosecond)
            })
            .prop_map(|(offset_seconds, local_second, nanosecond)| {
                let offset = Offset::from_seconds(offset_seconds)
                    .expect("offsets under 24 hours are within jiff's range");
                let instant_second = local_second - i64::from(offset_seconds);
                let timestamp = Timestamp::new(instant_second, nanosecond)
                    .expect("generated instant is within jiff's range");
                Rfc3339Timestamp::new(timestamp, offset)
                    .expect("generated offset and local year are within RFC 3339's range")
            })
            .boxed()
    }
}
