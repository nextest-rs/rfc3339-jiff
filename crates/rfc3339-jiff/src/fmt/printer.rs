// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

#[cfg(feature = "alloc")]
use crate::RangeError;
use crate::Rfc3339Timestamp;
#[cfg(feature = "alloc")]
use alloc::string::String;
use core::fmt;
#[cfg(feature = "alloc")]
use jiff::ZonedDateTime;

/// A printer for [RFC 3339] timestamps.
///
/// The default configuration (also used by [`Rfc3339Timestamp`]'s
/// [`Display`](fmt::Display) implementation) uses [`Precision::Auto`] and
/// [`ZeroOffset::Zulu`].
///
/// # Examples
///
/// ```
/// use rfc3339_jiff::{
///     Rfc3339Timestamp,
///     fmt::{DateTimePrinter, Precision, ZeroOffset},
/// };
///
/// let value: Rfc3339Timestamp = "2021-04-01T10:52:37-08:00".parse()?;
/// assert_eq!(
///     DateTimePrinter::new().rfc3339_timestamp_to_string(&value),
///     value.to_string(),
/// );
///
/// static JUNIT_TIMESTAMP_PRINTER: DateTimePrinter = DateTimePrinter::new()
///     .precision(Precision::Fixed(3))
///     .zero_offset(ZeroOffset::Numeric);
/// assert_eq!(
///     JUNIT_TIMESTAMP_PRINTER.rfc3339_timestamp_to_string(&value),
///     "2021-04-01T10:52:37.000-08:00",
/// );
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
#[derive(Clone, Copy, Debug)]
pub struct DateTimePrinter {
    precision: Precision,
    zero_offset: ZeroOffset,
}

impl DateTimePrinter {
    /// Creates a new timestamp printer with the default configuration.
    pub const fn new() -> Self {
        Self {
            precision: Precision::Auto,
            zero_offset: ZeroOffset::Zulu,
        }
    }

    /// Sets the precision to use for formatting the fractional second component of
    /// a time.
    ///
    /// The default is [`Precision::Auto`], which picks the precision based on the
    /// value.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfc3339_jiff::{
    ///     Rfc3339Timestamp,
    ///     fmt::{DateTimePrinter, Precision},
    /// };
    ///
    /// let auto = DateTimePrinter::new();
    /// let auto_si = DateTimePrinter::new().precision(Precision::AutoSi);
    /// let millisecond = DateTimePrinter::new().precision(Precision::Fixed(3));
    ///
    /// let whole: Rfc3339Timestamp = "2021-04-01T10:52:37Z".parse()?;
    /// assert_eq!(
    ///     auto.rfc3339_timestamp_to_string(&whole),
    ///     "2021-04-01T10:52:37Z"
    /// );
    /// assert_eq!(
    ///     auto_si.rfc3339_timestamp_to_string(&whole),
    ///     "2021-04-01T10:52:37Z"
    /// );
    /// assert_eq!(
    ///     millisecond.rfc3339_timestamp_to_string(&whole),
    ///     "2021-04-01T10:52:37.000Z"
    /// );
    ///
    /// let quarter: Rfc3339Timestamp = "2021-04-01T10:52:37.25Z".parse()?;
    /// assert_eq!(
    ///     auto.rfc3339_timestamp_to_string(&quarter),
    ///     "2021-04-01T10:52:37.25Z"
    /// );
    /// assert_eq!(
    ///     auto_si.rfc3339_timestamp_to_string(&quarter),
    ///     "2021-04-01T10:52:37.250Z"
    /// );
    /// assert_eq!(
    ///     millisecond.rfc3339_timestamp_to_string(&quarter),
    ///     "2021-04-01T10:52:37.250Z"
    /// );
    ///
    /// let precise: Rfc3339Timestamp = "2021-04-01T10:52:37.1234Z".parse()?;
    /// assert_eq!(
    ///     auto.rfc3339_timestamp_to_string(&precise),
    ///     "2021-04-01T10:52:37.1234Z"
    /// );
    /// assert_eq!(
    ///     auto_si.rfc3339_timestamp_to_string(&precise),
    ///     "2021-04-01T10:52:37.123400Z"
    /// );
    /// assert_eq!(
    ///     millisecond.rfc3339_timestamp_to_string(&precise),
    ///     "2021-04-01T10:52:37.123Z"
    /// );
    ///
    /// let clamped = DateTimePrinter::new().precision(Precision::Fixed(12));
    /// assert_eq!(
    ///     clamped.rfc3339_timestamp_to_string(&precise),
    ///     "2021-04-01T10:52:37.123400000Z"
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use = "this returns the new printer, and doesn't modify the original"]
    pub const fn precision(self, precision: Precision) -> Self {
        Self { precision, ..self }
    }

    /// Sets how a zero offset is written.
    ///
    /// The default is [`ZeroOffset::Zulu`].
    ///
    /// # Examples
    ///
    /// ```
    /// use rfc3339_jiff::{
    ///     Rfc3339Timestamp,
    ///     fmt::{DateTimePrinter, ZeroOffset},
    /// };
    ///
    /// let zulu = DateTimePrinter::new();
    /// let numeric = DateTimePrinter::new().zero_offset(ZeroOffset::Numeric);
    ///
    /// let utc: Rfc3339Timestamp = "2021-04-01T10:52:37Z".parse()?;
    /// assert_eq!(
    ///     zulu.rfc3339_timestamp_to_string(&utc),
    ///     "2021-04-01T10:52:37Z"
    /// );
    /// assert_eq!(
    ///     numeric.rfc3339_timestamp_to_string(&utc),
    ///     "2021-04-01T10:52:37+00:00"
    /// );
    ///
    /// let pacific: Rfc3339Timestamp = "2021-04-01T10:52:37-08:00".parse()?;
    /// assert_eq!(
    ///     zulu.rfc3339_timestamp_to_string(&pacific),
    ///     "2021-04-01T10:52:37-08:00"
    /// );
    /// assert_eq!(
    ///     numeric.rfc3339_timestamp_to_string(&pacific),
    ///     "2021-04-01T10:52:37-08:00"
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use = "this returns the new printer, and doesn't modify the original"]
    pub const fn zero_offset(self, zero_offset: ZeroOffset) -> Self {
        Self {
            zero_offset,
            ..self
        }
    }

    /// Formats an [`Rfc3339Timestamp`] into a string.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfc3339_jiff::{Rfc3339Timestamp, fmt::DateTimePrinter};
    ///
    /// let value: Rfc3339Timestamp = "2021-04-01T10:52:37.25-08:00".parse()?;
    /// assert_eq!(
    ///     DateTimePrinter::new().rfc3339_timestamp_to_string(&value),
    ///     "2021-04-01T10:52:37.25-08:00",
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[cfg(feature = "alloc")]
    pub fn rfc3339_timestamp_to_string(&self, timestamp: &Rfc3339Timestamp) -> String {
        let mut out = String::with_capacity(MAX_OUTPUT_LEN);
        self.print_rfc3339_timestamp(timestamp, &mut out)
            .expect("writing to a String always succeeds");
        out
    }

    /// Prints a [`ZonedDateTime`] as an [RFC 3339] timestamp.
    ///
    /// The displayed offset is the fixed offset in effect at that instant. For
    /// example, a [`ZonedDateTime`] in `America/Los_Angeles` is printed with
    /// `-08:00` or `-07:00` depending on whether daylight saving time is in
    /// effect at that moment.
    ///
    /// This method always allocates a string. To print directly to a writer,
    /// convert with `Rfc3339Timestamp::try_from(&zdt)?`, then call
    /// [`Self::print_rfc3339_timestamp`].
    ///
    /// # Errors
    ///
    /// Returns an error if the offset or the year can't be expressed in
    /// [RFC 3339]. See [`RangeError`] for the possible errors.
    ///
    /// # Examples
    ///
    /// ```
    /// use jiff::{
    ///     Timestamp, civil,
    ///     tz::{Offset, TimeZone},
    /// };
    /// use rfc3339_jiff::fmt::DateTimePrinter;
    ///
    /// // This string describes the rules for Pacific Time (America/Los_Angeles).
    /// let los_angeles = TimeZone::posix("PST8PDT,M3.2.0,M11.1.0")?;
    /// let printer = DateTimePrinter::new();
    ///
    /// let winter = civil::date(2024, 1, 15)
    ///     .at(9, 0, 0, 0)
    ///     .to_zoned_datetime(los_angeles.clone())?;
    /// assert_eq!(
    ///     printer.zoned_datetime_to_string(&winter)?,
    ///     "2024-01-15T09:00:00-08:00",
    /// );
    ///
    /// let summer = civil::date(2024, 7, 15)
    ///     .at(9, 0, 0, 0)
    ///     .to_zoned_datetime(los_angeles)?;
    /// assert_eq!(
    ///     printer.zoned_datetime_to_string(&summer)?,
    ///     "2024-07-15T09:00:00-07:00",
    /// );
    ///
    /// let with_seconds = TimeZone::fixed(Offset::from_seconds(30)?);
    /// let zdt = Timestamp::UNIX_EPOCH.to_zoned_datetime(with_seconds);
    /// printer
    ///     .zoned_datetime_to_string(&zdt)
    ///     .expect_err("an offset with a seconds part can't be written as RFC 3339");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    #[cfg(feature = "alloc")]
    pub fn zoned_datetime_to_string(&self, zdt: &ZonedDateTime) -> Result<String, RangeError> {
        let timestamp = Rfc3339Timestamp::try_from(zdt)?;
        Ok(self.rfc3339_timestamp_to_string(&timestamp))
    }

    /// Prints an [`Rfc3339Timestamp`] to the given writer.
    ///
    /// # Errors
    ///
    /// This returns an error when writing to the given [`fmt::Write`]
    /// implementation would fail. Some such implementations, like for `String`,
    /// never fail (unless memory allocation fails).
    ///
    /// # Examples
    ///
    /// ```
    /// use rfc3339_jiff::{Rfc3339Timestamp, fmt::DateTimePrinter};
    /// use std::fmt;
    ///
    /// let value: Rfc3339Timestamp = "2021-04-01T10:52:37.25-08:00".parse()?;
    ///
    /// let mut buf = String::from("started at ");
    /// DateTimePrinter::new().print_rfc3339_timestamp(&value, &mut buf)?;
    /// assert_eq!(buf, "started at 2021-04-01T10:52:37.25-08:00");
    ///
    /// struct StartedAt(Rfc3339Timestamp);
    ///
    /// impl fmt::Display for StartedAt {
    ///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    ///         f.write_str("started at ")?;
    ///         DateTimePrinter::new().print_rfc3339_timestamp(&self.0, f)
    ///     }
    /// }
    ///
    /// assert_eq!(
    ///     StartedAt(value).to_string(),
    ///     "started at 2021-04-01T10:52:37.25-08:00",
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn print_rfc3339_timestamp<W: fmt::Write>(
        &self,
        timestamp: &Rfc3339Timestamp,
        mut wtr: W,
    ) -> fmt::Result {
        // We use the civil datetime, not the timestamp, because the printed
        // fields are the date and time at the offset. Also, a `Timestamp`
        // before 1970 has negative nanoseconds, while a civil datetime's
        // nanoseconds are never negative.
        let datetime = timestamp.datetime();

        write!(
            wtr,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            datetime.year(),
            datetime.month(),
            datetime.day(),
            datetime.hour(),
            datetime.minute(),
            datetime.second(),
        )?;

        let nanos = datetime.subsec_nanosecond();
        match self.precision {
            Precision::Auto => {
                if nanos != 0 {
                    let mut fraction = nanos;
                    let mut digits = MAX_FRACTION_DIGITS;
                    while fraction % 10 == 0 {
                        fraction /= 10;
                        digits -= 1;
                    }
                    write!(wtr, ".{fraction:0width$}", width = usize::from(digits))?;
                }
            }
            Precision::AutoSi => {
                if nanos != 0 {
                    if nanos % 1_000_000 == 0 {
                        write!(wtr, ".{:03}", nanos / 1_000_000)?;
                    } else if nanos % 1_000 == 0 {
                        write!(wtr, ".{:06}", nanos / 1_000)?;
                    } else {
                        write!(wtr, ".{nanos:09}")?;
                    }
                }
            }
            Precision::Fixed(digits) => {
                let digits = digits.min(MAX_FRACTION_DIGITS);
                if digits > 0 {
                    let divisor = 10_i32.pow(9 - u32::from(digits));
                    write!(
                        wtr,
                        ".{:0width$}",
                        nanos / divisor,
                        width = usize::from(digits)
                    )?;
                }
            }
        }

        let offset_seconds = timestamp.offset().seconds();
        match (offset_seconds, self.zero_offset) {
            (0, ZeroOffset::Zulu) => wtr.write_char('Z'),
            (_, ZeroOffset::Zulu | ZeroOffset::Numeric) => {
                let sign = if offset_seconds < 0 { '-' } else { '+' };
                let total = offset_seconds.unsigned_abs();
                write!(wtr, "{sign}{:02}:{:02}", total / 3600, total / 60 % 60)
            }
        }
    }
}

impl Default for DateTimePrinter {
    fn default() -> Self {
        Self::new()
    }
}

/// Controls [`DateTimePrinter`]'s fractional seconds output.
///
/// Accepted by [`DateTimePrinter::precision`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Precision {
    /// Prints out as many fractional digits as are required to losslessly
    /// represent the timestamp, so trailing zeros are dropped.
    ///
    /// This is the same as jiff's default, and Temporal's
    /// `fractionalSecondDigits: "auto"`.
    Auto,
    /// Prints out 0, 3, 6, or 9 fractional digits, depending on how many
    /// digits are required to losslessly represent the timestamp.
    ///
    /// This is the same as chrono's [`SecondsFormat::AutoSi`].
    ///
    /// [`SecondsFormat::AutoSi`]: https://docs.rs/chrono/latest/chrono/format/enum.SecondsFormat.html#variant.AutoSi
    AutoSi,
    /// Prints out precisely this many fractional digits, even if they are all
    /// zeros. If this is 0, no fractional component is printed.
    ///
    /// Further digits are truncated rather than rounded, and values greater
    /// than 9 are clamped to 9.
    Fixed(u8),
}

const MAX_FRACTION_DIGITS: u8 = 9;

/// Controls [`DateTimePrinter`]'s output for an offset of zero.
///
/// Accepted by [`DateTimePrinter::zero_offset`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ZeroOffset {
    /// Writes a zero offset as `Z`.
    Zulu,
    /// Writes a zero offset as `+00:00`.
    Numeric,
}

// The longest output is 35 bytes, e.g.,
// `9999-12-31T21:59:00.999999999+23:59`.
#[cfg(feature = "alloc")]
pub(crate) const MAX_OUTPUT_LEN: usize = 35;
