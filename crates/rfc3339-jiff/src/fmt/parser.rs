// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

// This module does not have panics.
//
// * These lints prevent common sources of panicking.
// * Arithmetic bounds are argued next to each corresponding spot.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing,
    clippy::string_slice
)]

use crate::{
    InvalidField, Malformed, ParseError, ParseErrorKind, Rfc3339Timestamp,
    error::{Expected, FieldContext},
};
use jiff::{
    ZonedDateTime,
    civil::{Date, Time},
    tz::Offset,
};

pub(crate) static DEFAULT_DATETIME_PARSER: DateTimeParser = DateTimeParser::new();

/// A parser for [RFC 3339] timestamps.
///
/// The parser does not currently have any options. If you need a parser even
/// stricter than [RFC 3339], such as one that only allows `T` and `Z`, please
/// [file an issue] describing your use case.
///
/// # Grammar
///
/// The parser accepts this grammar, written in the ABNF notation of
/// [RFC 3339 §5.6]. `DIGIT` is an ASCII digit.
///
/// ```text
/// date-time      = full-date time-sep full-time
///
/// full-date      = date-fullyear "-" date-month "-" date-mday
/// date-fullyear  = 4DIGIT
/// date-month     = 2DIGIT  ; 01-12
/// date-mday      = 2DIGIT  ; 01-28, 01-29, 01-30, 01-31 based on month/year
///
/// time-sep       = "T" / "t" / " "
///
/// full-time      = partial-time time-offset
/// partial-time   = time-hour ":" time-minute ":" time-second [time-secfrac]
/// time-hour      = 2DIGIT  ; 00-23
/// time-minute    = 2DIGIT  ; 00-59
/// time-second    = 2DIGIT  ; 00-60, at any minute; 60 is read as 59
/// time-secfrac   = "." 1*DIGIT  ; digits after the 9th are ignored
///
/// time-offset    = "Z" / "z" / time-numoffset
/// time-numoffset = ("+" / "-") time-hour ":" time-minute
///                  ; "-00:00" is read as UTC
/// ```
///
/// The instant must also be no later than `9999-12-30T22:00:00.999999999Z`,
/// the latest instant that jiff can represent.
///
/// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
/// [RFC 3339 §5.6]: https://www.rfc-editor.org/info/rfc3339/#section-5.6
/// [file an issue]: https://github.com/nextest-rs/rfc3339-jiff/issues
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct DateTimeParser {}

impl DateTimeParser {
    /// Creates a new [RFC 3339] timestamp parser with the default
    /// configuration.
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    pub const fn new() -> Self {
        Self {}
    }

    /// Parses an [RFC 3339] timestamp into an [`Rfc3339Timestamp`].
    ///
    /// Returns an error if the string is invalid, or if it is valid but doesn't
    /// fit in the range of instants that jiff supports.
    ///
    /// # Examples
    ///
    /// ```
    /// use jiff::tz;
    /// use rfc3339_jiff::fmt::DateTimeParser;
    ///
    /// let parser = DateTimeParser::new();
    /// let value = parser.parse_rfc3339_timestamp("2024-12-19T14:22:33.25-08:00")?;
    /// assert_eq!(value.offset(), tz::offset(-8));
    /// assert_eq!(value.to_string(), "2024-12-19T14:22:33.25-08:00");
    ///
    /// parser
    ///     .parse_rfc3339_timestamp("2024-12-19T14:22:33-0800")
    ///     .expect_err("an offset without a colon is invalid");
    /// parser
    ///     .parse_rfc3339_timestamp("9999-12-31T23:59:59Z")
    ///     .expect_err("this instant is later than jiff can represent");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    pub fn parse_rfc3339_timestamp(&self, input: &str) -> Result<Rfc3339Timestamp, ParseError> {
        RawFields::scan(input)
            .and_then(RawFields::build)
            .map_err(|kind| ParseError::new(input, kind))
    }

    /// Parses a string into a [`ZonedDateTime`].
    ///
    /// The time zone of the resulting value is the fixed offset that the timestamp
    /// was written with, i.e., there isn't any associated daylight saving
    /// information.
    ///
    /// Returns an error under the same conditions as
    /// [`Self::parse_rfc3339_timestamp`].
    ///
    /// # Examples
    ///
    /// ```
    /// use jiff::{
    ///     ToSpan,
    ///     tz::{self, TimeZone},
    /// };
    /// use rfc3339_jiff::fmt::DateTimeParser;
    ///
    /// // This is UTC-8, e.g., Pacific Standard Time.
    /// let zdt = DateTimeParser::new().parse_zoned_datetime("2024-12-19T14:22:33-08:00")?;
    /// assert_eq!(zdt.time_zone(), &TimeZone::fixed(tz::offset(-8)));
    ///
    /// // Adding 6 months does not change the offset to Pacific Daylight Time (UTC-7).
    /// let later = zdt.checked_add(6.months())?;
    /// assert_eq!(later.offset(), tz::offset(-8));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn parse_zoned_datetime(&self, input: &str) -> Result<ZonedDateTime, ParseError> {
        Ok(self.parse_rfc3339_timestamp(input)?.to_zoned_datetime())
    }
}

impl Default for DateTimeParser {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug)]
struct RawFields {
    year: i16,
    month: TwoDigits,
    day: TwoDigits,
    hour: TwoDigits,
    minute: TwoDigits,
    second: TwoDigits,
    // This is an i32 because that's what `Time::new` takes.
    nanosecond: i32,
    offset: RawOffset,
}

impl RawFields {
    fn scan(input: &str) -> Result<Self, ParseErrorKind> {
        let mut scanner = Scanner::new(input);

        let mut year: i16 = 0;
        // With 4 digits, the year is at most 9999, which fits in an i16.
        for _ in 0..4 {
            year = year * 10 + i16::from(scanner.digit(Expected::YearDigit)?);
        }
        scanner.expect(b"-", Expected::DateSeparator)?;
        let month = scanner.two_digits(Expected::MonthDigit)?;
        scanner.expect(b"-", Expected::DateSeparator)?;
        let day = scanner.two_digits(Expected::DayDigit)?;
        if scanner.is_at_end() {
            return Err(ParseErrorKind::MissingTime);
        }

        // Notes in section 5.6 of RFC 3339 allow a lowercase `t`, and a space
        // in place of the `T`.
        scanner.expect(b"Tt ", Expected::DateTimeSeparator)?;
        let hour = scanner.two_digits(Expected::HourDigit)?;
        scanner.expect(b":", Expected::TimeSeparator)?;
        let minute = scanner.two_digits(Expected::MinuteDigit)?;
        scanner.expect(b":", Expected::TimeSeparator)?;
        let second = scanner.two_digits(Expected::SecondDigit)?;

        let fraction = if scanner.skip_if(b".") {
            Some(scanner.fraction()?)
        } else {
            None
        };
        if scanner.is_at_end() {
            return Err(ParseErrorKind::MissingOffset);
        }

        let offset = if scanner.skip_if(b"Zz") {
            RawOffset::Zulu
        } else {
            let sign = if scanner.skip_if(b"+") {
                Sign::Plus
            } else if scanner.skip_if(b"-") {
                Sign::Minus
            } else {
                let expected = match fraction {
                    Some(_) => Expected::FractionDigitOrOffset,
                    None => Expected::FractionOrOffset,
                };
                return Err(scanner.malformed(expected));
            };
            let hours = scanner.two_digits(Expected::OffsetHourDigit)?;
            scanner.expect(b":", Expected::OffsetSeparator)?;
            let minutes = scanner.two_digits(Expected::OffsetMinuteDigit)?;
            RawOffset::Numeric {
                sign,
                hours,
                minutes,
            }
        };
        if !scanner.is_at_end() {
            return Err(scanner.malformed(Expected::EndOfInput));
        }

        Ok(Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            nanosecond: fraction.unwrap_or(0),
            offset,
        })
    }

    fn build(self) -> Result<Rfc3339Timestamp, ParseErrorKind> {
        let invalid = |value: TwoDigits, context| {
            ParseErrorKind::InvalidField(InvalidField::new(value.value(), context))
        };

        // The year is four digits and day 1 always exists, so if this fails,
        // the month is wrong.
        let first_of_month = Date::new(self.year, self.month.as_i8(), 1)
            .map_err(|_| invalid(self.month, FieldContext::Month))?;
        let date = Date::new(self.year, self.month.as_i8(), self.day.as_i8()).map_err(|_| {
            invalid(
                self.day,
                FieldContext::Day {
                    year: self.year,
                    month: self.month.as_i8(),
                    days_in_month: first_of_month.days_in_month(),
                },
            )
        })?;

        // jiff can't represent leap seconds, so a second of 60 is read as 59
        // (though fractions are preserved). Another option is to read `:60.x`
        // as `:59.999999999`, which would keep leap seconds in order. We would
        // rather be consistent with jiff's parser than do that.
        let second = match self.second.as_i8() {
            60 => 59,
            second => second,
        };
        let time = Time::new(
            self.hour.as_i8(),
            self.minute.as_i8(),
            second,
            self.nanosecond,
        )
        .map_err(|_| {
            // The nanoseconds are at most 999,999,999 by construction, so one
            // of the three fields must be out of range. Report the leftmost
            // field.
            if self.hour.value() > 23 {
                invalid(self.hour, FieldContext::Hour)
            } else if self.minute.value() > 59 {
                invalid(self.minute, FieldContext::Minute)
            } else {
                invalid(self.second, FieldContext::Second)
            }
        })?;

        let offset = match self.offset {
            RawOffset::Zulu => Offset::UTC,
            RawOffset::Numeric {
                sign,
                hours,
                minutes,
            } => {
                // This is at most 99 * 3600 + 99 * 60 = 362,340, which easily
                // fits in an i32.
                let magnitude = i32::from(hours.value()) * 3600 + i32::from(minutes.value()) * 60;
                let seconds = match sign {
                    Sign::Plus => magnitude,
                    Sign::Minus => -magnitude,
                };
                // jiff rejects offsets beyond ±25:59:59. With hours up to 23,
                // the total is at most 88,740 seconds, so a failure here means
                // the hours are out of range.
                let offset = Offset::from_seconds(seconds)
                    .map_err(|_| invalid(hours, FieldContext::OffsetHours))?;
                // jiff allows offsets up to 25:59:59, but RFC 3339 only up to
                // 23:59.
                if hours.value() > 23 {
                    return Err(invalid(hours, FieldContext::OffsetHours));
                }
                if minutes.value() > 59 {
                    return Err(invalid(minutes, FieldContext::OffsetMinutes));
                }
                offset
            }
        };

        // This can only fail above `Timestamp::MAX`. The earliest instant the
        // grammar can express is `0000-01-01T00:00:00+23:59`, in the year -1 in
        // UTC, far above jiff's minimum in the year -9999.
        let timestamp = offset
            .to_timestamp(date.to_datetime(time))
            .map_err(|_| ParseErrorKind::AfterMaximum)?;
        Ok(Rfc3339Timestamp::from_parsed(timestamp, offset))
    }
}

#[derive(Clone, Copy, Debug)]
enum RawOffset {
    Zulu,
    Numeric {
        sign: Sign,
        hours: TwoDigits,
        minutes: TwoDigits,
    },
}

#[derive(Clone, Copy, Debug)]
enum Sign {
    Plus,
    Minus,
}

#[derive(Clone, Copy, Debug)]
struct TwoDigits(u8);

impl TwoDigits {
    fn value(self) -> u8 {
        self.0
    }

    fn as_i8(self) -> i8 {
        // A `TwoDigits` value is at most 99.
        self.0 as i8
    }
}

struct Scanner<'a> {
    input: &'a str,
    // Invariants:
    //
    // * Every byte before `position` is ASCII.
    // * `position` is always at a char boundary.
    position: usize,
}

impl<'a> Scanner<'a> {
    fn new(input: &'a str) -> Self {
        Self { input, position: 0 }
    }

    fn expect(&mut self, accepted: &[u8], expected: Expected) -> Result<(), ParseErrorKind> {
        if self.skip_if(accepted) {
            Ok(())
        } else {
            Err(self.malformed(expected))
        }
    }

    fn skip_if(&mut self, accepted: &[u8]) -> bool {
        match self.peek() {
            Some(byte) if accepted.contains(&byte) => {
                // `peek` returned a byte, so `position` is less than
                // `input.len()`, and adding 1 can't overflow.
                self.position += 1;
                true
            }
            Some(_) | None => false,
        }
    }

    fn fraction(&mut self) -> Result<i32, ParseErrorKind> {
        // This produces a value in the range [0, 999,999,999], which is within
        // i32's range, so it can't overflow.
        let mut nanosecond = i32::from(self.digit(Expected::FractionDigit)?);
        for _ in 1..9 {
            nanosecond = nanosecond * 10 + i32::from(self.try_digit().unwrap_or(0));
        }
        // Digits after the ninth are ignored (jiff only supports nanosecond
        // precision).
        while self.try_digit().is_some() {}
        Ok(nanosecond)
    }

    fn two_digits(&mut self, expected: Expected) -> Result<TwoDigits, ParseErrorKind> {
        let tens = self.digit(expected)?;
        let ones = self.digit(expected)?;
        // Each digit is at most 9, so this is at most 99, which fits in a u8.
        Ok(TwoDigits(tens * 10 + ones))
    }

    fn digit(&mut self, expected: Expected) -> Result<u8, ParseErrorKind> {
        self.try_digit().ok_or_else(|| self.malformed(expected))
    }

    fn try_digit(&mut self) -> Option<u8> {
        match self.peek() {
            Some(byte) if byte.is_ascii_digit() => {
                // `peek` returned a byte, so `position` is less than
                // `input.len()`, and adding 1 can't overflow.
                self.position += 1;
                // The byte is an ASCII digit, so it's at least `b'0'` and the
                // subtraction can't underflow.
                Some(byte - b'0')
            }
            Some(_) | None => None,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.input.as_bytes().get(self.position).copied()
    }

    fn is_at_end(&self) -> bool {
        self.position >= self.input.len()
    }

    fn malformed(&self, expected: Expected) -> ParseErrorKind {
        // `position` is always a char boundary, though `get` makes this
        // panic-free anyway.
        let found = self
            .input
            .get(self.position..)
            .and_then(|rest| rest.chars().next());
        ParseErrorKind::Malformed(Malformed::new(self.position, expected, found))
    }
}
