// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Tests for parity with chrono.

use crate::helpers::{MAX_SECOND, instant_parts, kind_name};
use chrono::{DateTime, FixedOffset, SecondsFormat, TimeZone as _};
use proptest::prelude::*;
use rfc3339_jiff::{
    Rfc3339Timestamp,
    fmt::{DateTimePrinter, Precision, ZeroOffset},
};
use std::fmt::Write as _;
use test_strategy::{Arbitrary, proptest};

fn chrono_timestamp_strategy() -> impl Strategy<Value = DateTime<FixedOffset>> {
    let nanos = prop_oneof![
        Just(0u32),
        (0u32..1_000).prop_map(|millis| millis * 1_000_000),
        (0u32..1_000_000).prop_map(|micros| micros * 1_000),
        0u32..1_000_000_000,
    ];
    // This generates values up to the end of the year 9999 in UTC, past jiff's
    // latest instant, so that we hit `AfterMaximum` cases.
    let secs = prop_oneof![
        Just(-62_167_219_200i64),
        Just(MAX_SECOND),
        MAX_SECOND - 86_400..=MAX_SECOND + 86_400,
        -62_167_219_200i64..=253_402_300_799i64,
    ];
    let offset_minutes = prop_oneof![
        Just(0i32),
        Just(1439i32),
        Just(-1439i32),
        -1439i32..=1439i32,
    ];
    (secs, nanos, offset_minutes).prop_filter_map(
        "local year is between 0 and 9999",
        |(secs, nanos, offset_minutes)| {
            let timestamp = FixedOffset::east_opt(offset_minutes * 60)?
                .timestamp_opt(secs, nanos)
                .single()?;
            let year = chrono::Datelike::year(&timestamp);
            (0..=9999).contains(&year).then_some(timestamp)
        },
    )
}

// The oracle compares raw numbers and doesn't call this crate's constructors,
// so a bug in `new` can't hide a bug in the parser.
fn assert_parses_like_chrono(input: &str) -> Result<(), TestCaseError> {
    let actual = input.parse::<Rfc3339Timestamp>();
    if input.contains('\u{2212}') {
        prop_assert!(
            actual.is_err(),
            "U+2212 is always rejected, but {:?} parsed as {:?}",
            input,
            actual
        );
        return Ok(());
    }
    let expected = match DateTime::parse_from_rfc3339(input) {
        Ok(expected) => expected,
        Err(_) => {
            prop_assert!(
                actual.is_err(),
                "chrono rejects {:?}, but it parsed as {:?}",
                input,
                actual
            );
            return Ok(());
        }
    };

    // chrono stores a leap second as a billion or more nanoseconds; modulo 1
    // billion is the documented `:60` → `:59` difference.
    let expected_second = expected.timestamp();
    let expected_nanosecond = expected.timestamp_subsec_nanos() % 1_000_000_000;
    if expected_second > MAX_SECOND {
        match &actual {
            Err(error) => prop_assert_eq!(
                kind_name(error.kind()),
                "after-maximum",
                "for input {:?}",
                input
            ),
            Ok(value) => prop_assert!(
                false,
                "{:?} is after jiff's maximum but parsed as {}",
                input,
                value
            ),
        }
        return Ok(());
    }

    let value = match actual {
        Ok(value) => value,
        Err(error) => {
            prop_assert!(
                false,
                "chrono accepts {:?}, but it was rejected: {}",
                input,
                error
            );
            return Ok(());
        }
    };
    prop_assert_eq!(
        instant_parts(value.timestamp()),
        (expected_second, expected_nanosecond),
        "instant for input {:?}",
        input
    );
    prop_assert_eq!(
        value.offset().seconds(),
        expected.offset().local_minus_utc(),
        "offset for input {:?}",
        input
    );
    prop_assert_eq!(
        Rfc3339Timestamp::new(value.timestamp(), value.offset()),
        Ok(value),
        "parsed value passes `new` for input {:?}",
        input
    );
    Ok(())
}

fn input_variant_strategy() -> impl Strategy<Value = String> {
    (
        chrono_timestamp_strategy(),
        prop_oneof![Just('T'), Just('t'), Just(' ')],
        any::<bool>(),
        prop_oneof![Just(""), Just("0"), Just("000"), Just("123456789")],
        any::<OffsetStyle>(),
    )
        .prop_map(
            |(timestamp, separator, force_fraction, extra_digits, offset_style)| {
                let mut s = timestamp
                    .format(&format!("%Y-%m-%d{separator}%H:%M:%S"))
                    .to_string();
                let nanos = timestamp.timestamp_subsec_nanos();
                if nanos != 0 || force_fraction {
                    write!(s, ".{nanos:09}{extra_digits}").expect("writing to a String succeeds");
                }
                s.push_str(&format_offset(
                    offset_style,
                    timestamp.offset().local_minus_utc(),
                ));
                s
            },
        )
}

#[derive(Clone, Copy, Debug, Arbitrary)]
enum OffsetStyle {
    Canonical,
    PlusZero,
    MinusZero,
    LowercaseZ,
}

fn format_offset(style: OffsetStyle, offset_seconds: i32) -> String {
    let sign = if offset_seconds < 0 { '-' } else { '+' };
    let minutes = offset_seconds.abs() / 60;
    let (hours, minutes) = (minutes / 60, minutes % 60);
    match (style, offset_seconds) {
        (OffsetStyle::PlusZero, 0) => "+00:00".to_owned(),
        (OffsetStyle::MinusZero, 0) => "-00:00".to_owned(),
        (OffsetStyle::LowercaseZ, 0) => "z".to_owned(),
        (OffsetStyle::Canonical, 0) => "Z".to_owned(),
        (
            OffsetStyle::Canonical
            | OffsetStyle::PlusZero
            | OffsetStyle::MinusZero
            | OffsetStyle::LowercaseZ,
            _,
        ) => format!("{sign}{hours:02}:{minutes:02}"),
    }
}

fn mutated_input_strategy() -> impl Strategy<Value = String> {
    let insertion = prop_oneof![
        (b'0'..=b'9').prop_map(char::from),
        // This arm covers every ASCII character, including control characters
        // such as a newline or a tab.
        (0u8..=0x7f).prop_map(char::from),
        prop::sample::select(vec![
            '-',
            ':',
            '.',
            ',',
            '+',
            'T',
            't',
            ' ',
            'Z',
            'z',
            '[',
            ']',
            '\u{e9}',
            // U+2212 MINUS SIGN is accepted by chrono but not by us.
            '\u{2212}',
            '\u{663}',
            '\u{1F600}',
        ]),
    ];
    let edit = (any::<EditKind>(), any::<prop::sample::Index>(), insertion);
    (input_variant_strategy(), prop::collection::vec(edit, 1..4)).prop_map(|(mut input, edits)| {
        for (kind, index, character) in edits {
            let boundaries: Vec<usize> = input
                .char_indices()
                .map(|(i, _)| i)
                .chain(std::iter::once(input.len()))
                .collect();
            let at = boundaries[index.index(boundaries.len())];
            match kind {
                EditKind::Insert => input.insert(at, character),
                EditKind::Delete if at < input.len() => {
                    input.remove(at);
                }
                EditKind::Replace if at < input.len() => {
                    input.remove(at);
                    input.insert(at, character);
                }
                EditKind::Delete | EditKind::Replace => input.push(character),
            }
        }
        input
    })
}

#[derive(Clone, Copy, Debug, Arbitrary)]
enum EditKind {
    Insert,
    Delete,
    Replace,
}

fn structured_variant_strategy() -> impl Strategy<Value = String> {
    chrono_timestamp_strategy().prop_flat_map(|timestamp| {
        let offset_seconds = timestamp.offset().local_minus_utc();
        let sign = if offset_seconds < 0 { '-' } else { '+' };
        let offset_minutes = offset_seconds.abs() / 60;
        let (hh, mm) = (offset_minutes / 60, offset_minutes % 60);
        let year = format!("{:04}", chrono::Datelike::year(&timestamp));
        let date = (
            prop_oneof![
                6 => Just(year.clone()),
                1 => Just(format!("+00{year}")),
                1 => field_variant(year),
            ],
            separator_variant("-", &["", "/", "_"]),
            field_variant(timestamp.format("%m").to_string()),
            separator_variant("-", &["", "/", "_"]),
            field_variant(timestamp.format("%d").to_string()),
        );
        let time = (
            field_variant(timestamp.format("%H").to_string()),
            separator_variant(":", &["", ".", "-"]),
            field_variant(timestamp.format("%M").to_string()),
            separator_variant(":", &["", ".", "-"]),
            prop_oneof![
                8 => field_variant(timestamp.format("%S").to_string()),
                1 => Just("60".to_owned()),
            ],
        );
        let fraction = prop_oneof![
            Just(String::new()),
            (separator_variant(".", &[","]), "[0-9]{0,12}")
                .prop_map(|(separator, digits)| format!("{separator}{digits}")),
        ];
        let offset = prop::sample::select(vec![
            "Z".to_owned(),
            "z".to_owned(),
            format!("{sign}{hh:02}:{mm:02}"),
            format!("{sign}{hh:02}{mm:02}"),
            format!("{sign}{hh:02}"),
            format!("{sign}{hh:02}:{mm:02}:00"),
            format!("{sign}{hh:02}:{mm:02}:00.5"),
            format!("{sign}{hh}:{mm:02}"),
            format!("{sign}{hh:02}:{mm:02}[UTC]"),
            "Z[u-ca=iso8601]".to_owned(),
            format!(" {sign}{hh:02}:{mm:02}"),
            format!("\u{2212}{hh:02}:{mm:02}"),
            String::new(),
        ]);
        (
            date,
            separator_variant("T", &["t", " ", "", "_", "  "]),
            time,
            fraction,
            offset,
        )
            .prop_map(
                |(
                    (year, date_separator_1, month, date_separator_2, day),
                    date_time_separator,
                    (hour, time_separator_1, minute, time_separator_2, second),
                    fraction,
                    offset,
                )| {
                    format!(
                        "{year}{date_separator_1}{month}{date_separator_2}{day}\
                         {date_time_separator}\
                         {hour}{time_separator_1}{minute}{time_separator_2}{second}\
                         {fraction}{offset}"
                    )
                },
            )
    })
}

fn field_variant(value: String) -> impl Strategy<Value = String> {
    prop_oneof![
        6 => Just(value),
        1 => "[0-9]{1,3}",
        1 => Just(String::new()),
    ]
}

fn separator_variant(
    canonical: &'static str,
    alternatives: &'static [&'static str],
) -> impl Strategy<Value = &'static str> {
    prop_oneof![
        6 => Just(canonical),
        1 => prop::sample::select(alternatives),
    ]
}

#[proptest(cases = 2048)]
fn valid_inputs_parse_like_chrono(#[strategy(input_variant_strategy())] input: String) {
    prop_assert!(
        DateTime::parse_from_rfc3339(&input).is_ok(),
        "chrono accepts generated input {:?}",
        input
    );
    assert_parses_like_chrono(&input)?;
}

#[proptest(cases = 8192)]
fn mutated_inputs_parse_like_chrono(#[strategy(mutated_input_strategy())] input: String) {
    assert_parses_like_chrono(&input)?;
}

#[proptest(cases = 8192)]
fn structured_variants_parse_like_chrono(#[strategy(structured_variant_strategy())] input: String) {
    assert_parses_like_chrono(&input)?;
}

#[proptest(cases = 8192)]
fn malformed_offsets_are_char_boundaries(#[strategy(mutated_input_strategy())] input: String) {
    let error = match input.parse::<Rfc3339Timestamp>() {
        Ok(_) => return Ok(()),
        Err(error) => error,
    };
    let rfc3339_jiff::ParseErrorKind::Malformed(malformed) = error.kind() else {
        return Ok(());
    };
    let offset = malformed.byte_offset();
    prop_assert!(
        input.is_char_boundary(offset),
        "offset {} in {:?}",
        offset,
        input
    );
    let ended = error.to_string().ends_with("but the input ended");
    prop_assert_eq!(ended, offset == input.len(), "for input {:?}", input);
}

#[proptest(cases = 4096)]
fn after_maximum_matches_the_civil_bound(
    #[strategy(-1439i32..=1439)] offset_minutes: i32,
    #[strategy(-200_000i64..=200_000)] seconds_from_max: i64,
) {
    let offset = jiff::tz::Offset::from_seconds(offset_minutes * 60).expect("valid offset");
    let max_local = offset.to_datetime(jiff::Timestamp::MAX);
    let max_utc_whole_second = jiff::civil::date(9999, 12, 30).at(22, 0, 0, 0);
    let Ok(local) =
        max_utc_whole_second.checked_add(jiff::SignedDuration::from_secs(seconds_from_max))
    else {
        // Past 9999-12-31T23:59:59, there's no four-digit year to write.
        return Ok(());
    };
    let sign = if offset_minutes < 0 { '-' } else { '+' };
    let input = format!(
        "{}{sign}{:02}:{:02}",
        local.strftime("%Y-%m-%dT%H:%M:%S"),
        offset_minutes.unsigned_abs() / 60,
        offset_minutes.unsigned_abs() % 60
    );
    let result = input.parse::<Rfc3339Timestamp>();
    let after = local > max_local;
    match result {
        Ok(_) => prop_assert!(!after, "{:?} should be after the maximum", input),
        Err(error) => {
            prop_assert!(after, "{:?} was rejected: {}", input, error);
            prop_assert_eq!(kind_name(error.kind()), "after-maximum");
        }
    }
}

fn to_chrono(value: Rfc3339Timestamp) -> DateTime<FixedOffset> {
    let (second, nanosecond) = instant_parts(value.timestamp());
    FixedOffset::east_opt(value.offset().seconds())
        .expect("offset is within chrono's range")
        .timestamp_opt(second, nanosecond)
        .single()
        .expect("instant is within chrono's range")
}

#[proptest(cases = 4096)]
fn output_matches_chrono(value: Rfc3339Timestamp) {
    let chrono = to_chrono(value);
    let precisions = [
        (Precision::AutoSi, SecondsFormat::AutoSi),
        (Precision::Fixed(0), SecondsFormat::Secs),
        (Precision::Fixed(3), SecondsFormat::Millis),
        (Precision::Fixed(6), SecondsFormat::Micros),
        (Precision::Fixed(9), SecondsFormat::Nanos),
    ];
    let zero_offsets = [(ZeroOffset::Zulu, true), (ZeroOffset::Numeric, false)];
    for (precision, seconds_format) in precisions {
        for (zero_offset, use_z) in zero_offsets {
            let printer = DateTimePrinter::new()
                .precision(precision)
                .zero_offset(zero_offset);
            prop_assert_eq!(
                printer.rfc3339_timestamp_to_string(&value),
                chrono.to_rfc3339_opts(seconds_format, use_z),
                "for {:?} and {:?}",
                precision,
                zero_offset
            );
        }
    }
}

#[proptest(cases = 2048)]
fn deserialize_chrono_output(
    #[strategy(chrono_timestamp_strategy())] expected: DateTime<FixedOffset>,
) {
    prop_assume!(expected.timestamp() <= MAX_SECOND);
    let json = serde_json::to_string(&expected).expect("chrono serializes");
    let actual: Rfc3339Timestamp = serde_json::from_str(&json).expect("chrono output deserializes");
    prop_assert_eq!(to_chrono(actual), expected);
    prop_assert_eq!(
        actual.offset().seconds(),
        expected.offset().local_minus_utc()
    );
}
