// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

#[cfg(feature = "alloc")]
use alloc::boxed::Box;
use core::{fmt, ops::RangeInclusive};
use jiff::tz::Offset;

/// The error returned when a string isn't a valid [RFC 3339] timestamp.
///
/// # Examples
///
/// ```
/// use rfc3339_jiff::Rfc3339Timestamp;
///
/// let error = "2021-04-01T10:52Z"
///     .parse::<Rfc3339Timestamp>()
///     .expect_err("a time without seconds is rejected");
/// assert_eq!(
///     error.to_string(),
///     "invalid RFC 3339 timestamp \"2021-04-01T10:52Z\": expected `:` between the hour, \
///      minute and second at byte offset 16, found 'Z'",
/// );
/// ```
///
/// To handle an error programmatically, use [`ParseError::kind`].
///
/// Without the `alloc` feature, the error can't keep a copy of the input. In
/// that case [`ParseError::input`] isn't available, and the message above
/// would start with `invalid RFC 3339 timestamp: expected` instead.
///
/// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    #[cfg(feature = "alloc")]
    input: Box<str>,
    kind: ParseErrorKind,
}

impl ParseError {
    #[cfg(feature = "alloc")]
    pub(crate) fn new(input: &str, kind: ParseErrorKind) -> Self {
        Self {
            input: input.into(),
            kind,
        }
    }

    #[cfg(not(feature = "alloc"))]
    pub(crate) fn new(_input: &str, kind: ParseErrorKind) -> Self {
        Self { kind }
    }

    /// Returns the input that failed to parse.
    #[cfg(feature = "alloc")]
    pub fn input(&self) -> &str {
        &self.input
    }

    /// Returns the reason the input was rejected.
    pub fn kind(&self) -> &ParseErrorKind {
        &self.kind
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid RFC 3339 timestamp")?;
        #[cfg(feature = "alloc")]
        {
            f.write_str(" \"")?;
            let mut chars = self.input.chars();
            for c in chars.by_ref().take(MAX_SHOWN_INPUT_CHARS) {
                write!(f, "{}", c.escape_debug())?;
            }
            if chars.next().is_some() {
                write!(f, "...\" ({} bytes)", self.input.len())?;
            } else {
                f.write_str("\"")?;
            }
        }
        write!(f, ": {}", self.kind)
    }
}

impl core::error::Error for ParseError {}

#[cfg(feature = "alloc")]
const MAX_SHOWN_INPUT_CHARS: usize = 64;

/// The reason an input string was rejected.
///
/// Possible problems are grouped into:
///
/// * Format problems: [`Malformed`], [`MissingTime`], and [`MissingOffset`].
/// * Value problems: [`InvalidField`], [`AfterMaximum`].
///
/// Format problems are reported before value problems. Within each group, the
/// problem encountered first when parsing the timestamp from left to right is
/// reported.
///
/// [`Malformed`]: ParseErrorKind::Malformed
/// [`MissingTime`]: ParseErrorKind::MissingTime
/// [`MissingOffset`]: ParseErrorKind::MissingOffset
/// [`InvalidField`]: ParseErrorKind::InvalidField
/// [`AfterMaximum`]: ParseErrorKind::AfterMaximum
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseErrorKind {
    /// The input doesn't match the syntax of an [RFC 3339] timestamp. For
    /// example, `abc` (not a timestamp at all), or `2021-04-01T10:52Z` (number
    /// of seconds missing).
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    Malformed(Malformed),

    /// The input ends after the date. For example, `2021-04-01`.
    ///
    /// A valid [RFC 3339] timestamp consists of a date, a time, and a UTC
    /// offset.
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    MissingTime,

    /// The input ends after the time, without a UTC offset. For example,
    /// `2021-04-01T10:52:37`.
    ///
    /// A valid [RFC 3339] timestamp consists of a date, a time, and a UTC
    /// offset.
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    MissingOffset,

    /// A two-digit field's value is outside the valid range. For example,
    /// `2021-13-01T10:52:37Z` (month 13), or `2021-02-29T10:52:37Z` (February
    /// 29 in a non-leap year).
    InvalidField(InvalidField),

    /// The instant is later than `9999-12-30T22:00:00.999999999Z`, the latest
    /// instant that jiff can represent.
    AfterMaximum,
}

impl fmt::Display for ParseErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(malformed) => malformed.fmt(f),
            Self::MissingTime => f.write_str(
                "the date is not followed by a time; RFC 3339 needs a date, a time and a UTC \
                 offset, as in `2021-04-01T10:52:37Z`",
            ),
            Self::MissingOffset => f.write_str(
                "the time is not followed by a UTC offset; add `Z` if the time is in UTC, or an \
                 offset such as `-08:00`",
            ),
            Self::InvalidField(invalid) => invalid.fmt(f),
            Self::AfterMaximum => f.write_str(
                "the instant is later than 9999-12-30T22:00:00.999999999Z, the latest instant \
                 that jiff can represent",
            ),
        }
    }
}

/// An input string is malformed.
///
/// Part of [`ParseErrorKind::Malformed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Malformed {
    byte_offset: usize,
    expected: Expected,
    found: Option<char>,
}

impl Malformed {
    pub(crate) fn new(byte_offset: usize, expected: Expected, found: Option<char>) -> Self {
        Self {
            byte_offset,
            expected,
            found,
        }
    }

    /// Returns the zero-based byte offset in the input at which the format
    /// stopped being valid [RFC 3339].
    ///
    /// This is always on a character boundary of the input, and is always
    /// `input.len()` or less.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfc3339_jiff::{ParseErrorKind, Rfc3339Timestamp};
    ///
    /// fn byte_offset(input: &str) -> usize {
    ///     let error = input
    ///         .parse::<Rfc3339Timestamp>()
    ///         .expect_err("input is malformed");
    ///     let ParseErrorKind::Malformed(malformed) = error.kind() else {
    ///         panic!("expected Malformed, found {error:?}");
    ///     };
    ///     malformed.byte_offset()
    /// }
    ///
    /// // The offset is missing the colon between its hours and minutes.
    /// let input = "2021-04-01T10:52:37-0800";
    /// assert_eq!(byte_offset(input), 22);
    /// assert_eq!(&input[byte_offset(input)..], "00");
    ///
    /// // U+2212 MINUS SIGN is accepted by chrono, but not by this parser.
    /// let input = "2021-04-01T10:52:37\u{2212}08:00";
    /// assert_eq!(byte_offset(input), 19);
    /// assert_eq!(&input[byte_offset(input)..], "\u{2212}08:00");
    ///
    /// // If the input ends early, the offset is the same as the input
    /// // length.
    /// let input = "2021-04-01T10:52";
    /// assert_eq!(byte_offset(input), input.len());
    /// ```
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    pub fn byte_offset(&self) -> usize {
        self.byte_offset
    }
}

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "expected {} at byte offset {}, ",
            self.expected, self.byte_offset
        )?;
        let Some(found) = self.found else {
            return f.write_str("but the input ended");
        };
        if (' '..='~').contains(&found) {
            write!(f, "found '{found}'")?;
        } else {
            // Print out the Unicode code point so users can tell look-alikes
            // like U+2212 MINUS SIGN apart.
            write!(
                f,
                "found '{}' (U+{:04X})",
                found.escape_debug(),
                u32::from(found)
            )?;
        }
        if found == '\u{2212}' && self.expected.is_offset_start() {
            // U+2212 is accepted by chrono. Provide a hint to the user.
            f.write_str("; use the ASCII `-` for a negative offset")?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Expected {
    YearDigit,
    DateSeparator,
    MonthDigit,
    DayDigit,
    DateTimeSeparator,
    HourDigit,
    TimeSeparator,
    MinuteDigit,
    SecondDigit,
    FractionOrOffset,
    FractionDigit,
    FractionDigitOrOffset,
    OffsetHourDigit,
    OffsetSeparator,
    OffsetMinuteDigit,
    EndOfInput,
}

impl Expected {
    fn is_offset_start(self) -> bool {
        match self {
            Self::FractionOrOffset | Self::FractionDigitOrOffset => true,
            Self::YearDigit
            | Self::DateSeparator
            | Self::MonthDigit
            | Self::DayDigit
            | Self::DateTimeSeparator
            | Self::HourDigit
            | Self::TimeSeparator
            | Self::MinuteDigit
            | Self::SecondDigit
            | Self::FractionDigit
            | Self::OffsetHourDigit
            | Self::OffsetSeparator
            | Self::OffsetMinuteDigit
            | Self::EndOfInput => false,
        }
    }
}

impl fmt::Display for Expected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::YearDigit => "a digit of the year",
            Self::DateSeparator => "`-` between the year, month and day",
            Self::MonthDigit => "a digit of the month",
            Self::DayDigit => "a digit of the day",
            Self::DateTimeSeparator => "`T`, `t` or a space between the date and the time",
            Self::HourDigit => "a digit of the hour",
            Self::TimeSeparator => "`:` between the hour, minute and second",
            Self::MinuteDigit => "a digit of the minute",
            Self::SecondDigit => "a digit of the second",
            Self::FractionOrOffset => {
                "`.` or a UTC offset (`Z`, `+HH:MM` or `-HH:MM`) after the seconds"
            }
            Self::FractionDigit => "a digit after the `.`",
            Self::FractionDigitOrOffset => {
                "another digit or a UTC offset (`Z`, `+HH:MM` or `-HH:MM`)"
            }
            Self::OffsetHourDigit => "a digit of the offset's hours",
            Self::OffsetSeparator => "`:` between the offset's hours and minutes",
            Self::OffsetMinuteDigit => "a digit of the offset's minutes",
            Self::EndOfInput => "the end of the timestamp",
        })
    }
}

/// A two-digit field's value is outside its valid range.
///
/// # Examples
///
/// ```
/// use rfc3339_jiff::{Field, ParseErrorKind, Rfc3339Timestamp};
///
/// let error = "2021-02-29T10:52:37Z"
///     .parse::<Rfc3339Timestamp>()
///     .expect_err("2021 is not a leap year");
/// let ParseErrorKind::InvalidField(invalid) = error.kind() else {
///     panic!("expected InvalidField, found {error:?}");
/// };
/// assert_eq!(invalid.field(), Field::Day);
/// assert_eq!(invalid.value(), 29);
/// assert_eq!(invalid.valid_range(), 1..=28);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidField {
    value: u8,
    context: FieldContext,
}

impl InvalidField {
    pub(crate) fn new(value: u8, context: FieldContext) -> Self {
        Self { value, context }
    }

    /// Returns which field was out of range.
    pub fn field(&self) -> Field {
        match self.context {
            FieldContext::Month => Field::Month,
            FieldContext::Day { .. } => Field::Day,
            FieldContext::Hour => Field::Hour,
            FieldContext::Minute => Field::Minute,
            FieldContext::Second => Field::Second,
            FieldContext::OffsetHours => Field::OffsetHours,
            FieldContext::OffsetMinutes => Field::OffsetMinutes,
        }
    }

    /// Returns the value that was written.
    pub fn value(&self) -> u8 {
        self.value
    }

    /// Returns the valid range for the field.
    pub fn valid_range(&self) -> RangeInclusive<u8> {
        match self.context {
            FieldContext::Month => 1..=12,
            FieldContext::Day { days_in_month, .. } => 1..=days_in_month.unsigned_abs(),
            FieldContext::Hour => 0..=23,
            FieldContext::Minute => 0..=59,
            FieldContext::Second => 0..=60,
            FieldContext::OffsetHours => 0..=23,
            FieldContext::OffsetMinutes => 0..=59,
        }
    }
}

impl fmt::Display for InvalidField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let range = self.valid_range();
        write!(
            f,
            "{} {} is not between {} and {}",
            self.field(),
            self.value,
            range.start(),
            range.end()
        )?;
        match self.context {
            FieldContext::Day {
                year,
                month,
                days_in_month,
            } => write!(f, " ({year:04}-{month:02} has {days_in_month} days)"),
            FieldContext::Second => f.write_str(" (60 is accepted as a leap second)"),
            FieldContext::Month
            | FieldContext::Hour
            | FieldContext::Minute
            | FieldContext::OffsetHours
            | FieldContext::OffsetMinutes => Ok(()),
        }
    }
}

/// A two-digit field of an [RFC 3339] timestamp.
///
/// Returned by [`InvalidField::field`].
///
/// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Field {
    /// The month, from 1 to 12.
    Month,
    /// The day of the month, from 1 to the number of days in that month.
    Day,
    /// The hour, from 0 to 23.
    Hour,
    /// The minute, from 0 to 59.
    Minute,
    /// The second, from 0 to 60.
    ///
    /// 60 is accepted as a leap second and treated as 59.
    Second,
    /// The hours of the UTC offset, from 0 to 23.
    OffsetHours,
    /// The minutes of the UTC offset, from 0 to 59.
    OffsetMinutes,
}

impl fmt::Display for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Month => "month",
            Self::Day => "day",
            Self::Hour => "hour",
            Self::Minute => "minute",
            Self::Second => "second",
            Self::OffsetHours => "offset hours",
            Self::OffsetMinutes => "offset minutes",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FieldContext {
    Month,
    Day {
        year: i16,
        month: i8,
        days_in_month: i8,
    },
    Hour,
    Minute,
    Second,
    OffsetHours,
    OffsetMinutes,
}

/// The error returned when an instant and an offset can't be represented in
/// [RFC 3339].
///
/// Here, "range" means the set of values [RFC 3339] can express. This is the
/// same word that [`jiff`] uses; for example, see [`jiff::Error::is_range`].
///
/// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RangeError {
    /// The offset has a seconds part, such as `-04:56:02`.
    ///
    /// An [RFC 3339] offset can only have hours and minutes.
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    #[non_exhaustive]
    OffsetNotWholeMinutes {
        /// The offset that was rejected.
        offset: Offset,
    },

    /// The offset is 24 hours or more from UTC.
    ///
    /// [RFC 3339] only supports UTC offsets from -23:59 to +23:59.
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    #[non_exhaustive]
    OffsetOutOfRange {
        /// The offset that was rejected.
        offset: Offset,
    },

    /// The year, as would be printed out by
    /// [`Rfc3339Timestamp`](crate::Rfc3339Timestamp)'s `Display` implementation,
    /// is not valid in [RFC 3339].
    ///
    /// [RFC 3339] requires that the year is from 0 to 9999, inclusive.
    ///
    /// This is only returned for years below 0, because [`jiff`] cannot
    /// represent years above 9999.
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    #[non_exhaustive]
    YearOutOfRange {
        /// The year that was rejected.
        year: i16,
    },
}

impl fmt::Display for RangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OffsetNotWholeMinutes { offset } => write!(
                f,
                "offset {} has a seconds part, but an RFC 3339 offset has only hours and \
                 minutes; round the offset to a whole minute, or convert the value to UTC",
                DisplayOffset(*offset)
            ),
            Self::OffsetOutOfRange { offset } => write!(
                f,
                "offset {} is not between -23:59 and +23:59, which is the range of an RFC 3339 \
                 offset; convert the value to an offset in that range, such as UTC",
                DisplayOffset(*offset)
            ),
            Self::YearOutOfRange { year } => write!(
                f,
                "year {year} (in the value's own offset) is not between 0 and 9999, which is the \
                 range of an RFC 3339 year"
            ),
        }
    }
}

impl core::error::Error for RangeError {}

// Format offsets explicitly to avoid depending on jiff's output.
pub(crate) struct DisplayOffset(pub(crate) Offset);

impl fmt::Display for DisplayOffset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total = self.0.seconds();
        let sign = if total < 0 { '-' } else { '+' };
        let total = total.unsigned_abs();
        let hours = total / 3600;
        let minutes = total / 60 % 60;
        let seconds = total % 60;
        write!(f, "{sign}{hours:02}:{minutes:02}")?;
        if seconds != 0 {
            write!(f, ":{seconds:02}")?;
        }
        Ok(())
    }
}

// This test is here and not in the rfc3339-jiff-tests crate because that crate
// always builds this one with `alloc`. The test harness does `extern crate std`
// so that the test can call `to_string`.
#[cfg(all(test, not(feature = "alloc")))]
mod tests {
    extern crate std;

    use crate::Rfc3339Timestamp;
    use std::string::ToString;

    #[test]
    fn parse_error_without_alloc_leaves_out_the_input() {
        let error = "2021-04-01T10:52Z"
            .parse::<Rfc3339Timestamp>()
            .expect_err("a time without seconds is rejected");
        assert_eq!(
            error.to_string(),
            "invalid RFC 3339 timestamp: expected `:` between the hour, minute and second at \
             byte offset 16, found 'Z'",
        );

        let other_input = "1999-12-31T23:59Z"
            .parse::<Rfc3339Timestamp>()
            .expect_err("a time without seconds is rejected");
        assert_eq!(
            error, other_input,
            "without the input, two errors of the same kind at the same offset are equal",
        );
    }
}
