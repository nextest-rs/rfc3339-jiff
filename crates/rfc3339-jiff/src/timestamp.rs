// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::{
    ParseError, RangeError,
    fmt::{DateTimePrinter, Precision, parser::DEFAULT_DATETIME_PARSER},
};
use core::{fmt, str::FromStr};
use jiff::{
    Timestamp, ZonedDateTime, civil,
    tz::{Offset, TimeZone},
};

/// An instant, together with the UTC offset it was written with.
///
/// This type is a combination of a [`jiff::Timestamp`] and an [`Offset`],
/// limited to values that [RFC 3339] can express.
///
/// * The offset must be a whole number of minutes and less than 24 hours
///   from UTC.
/// * The year, as would be printed out by the [`Display`] implementation, must
///   be from 0 to 9999, inclusive.
///
/// # Differences from [`ZonedDateTime`]
///
/// An `Rfc3339Timestamp` is similar in spirit to a [`jiff::ZonedDateTime`],
/// with the following differences:
///
/// * Not all [`ZonedDateTime`] values can be represented as [RFC 3339] values.
///   For example, UTC offsets that aren't a whole number of minutes, or that
///   are 24 hours or more from UTC, are not supported.
/// * [`ZonedDateTime`] can represent both fixed offsets like `-08:00`, and
///   named time zones with daylight saving time information like
///   `America/Los_Angeles`. `Rfc3339Timestamp` can only represent fixed
///   offsets.
/// * The [`Eq`] and [`Hash`] implementations for [`ZonedDateTime`] ignore the
///   offset. For `Rfc3339Timestamp`, they include the offset.
/// * [`ZonedDateTime`] implements [`Ord`], comparing instants.
///   `Rfc3339Timestamp` doesn't implement [`Ord`]. To order values, compare
///   the instants returned by [`timestamp`](Self::timestamp).
/// * [`ZonedDateTime`] is only [`Clone`], while `Rfc3339Timestamp` is also
///   [`Copy`].
/// * [`ZonedDateTime`] includes APIs for arithmetic, rounding, and time zone
///   conversions. `Rfc3339Timestamp` does not.
///
/// # [`Display`] and [`FromStr`]
///
/// * The [`FromStr`] implementation parses a string into an `Rfc3339Timestamp`.
/// * The [`Display`] implementation formats the timestamp as an [RFC 3339]
///   string.
///
/// The [`Display`] implementation interprets precision such as `{:.3}` to mean
/// the number of fractional second digits, and ignores width and alignment.
///
/// It is guaranteed that if a value of this type is displayed without a
/// precision, then parsed, then the resulting timestamp is equal to the
/// original. With a precision, fractional digits may be truncated, so the
/// parsed timestamp may differ from the original.
///
/// # Examples
///
/// ```
/// use jiff::{civil, tz};
/// use rfc3339_jiff::Rfc3339Timestamp;
///
/// // Parse a timestamp using str::parse.
/// let timestamp: Rfc3339Timestamp = "2024-12-19T14:22:33.25-08:00".parse()?;
/// assert_eq!(timestamp.offset(), tz::offset(-8));
/// assert_eq!(
///     timestamp.datetime(),
///     civil::date(2024, 12, 19).at(14, 22, 33, 250_000_000),
/// );
///
/// // Display it with ToString or fmt::Display. By default, fractional
/// // seconds are printed with as many digits as needed.
/// assert_eq!(timestamp.to_string(), "2024-12-19T14:22:33.25-08:00");
///
/// // Precision sets the number of fractional digits. Further digits are
/// // truncated, and a precision above 9 is treated as 9. This is the same
/// // as jiff's Timestamp.
/// assert_eq!(format!("{timestamp:.1}"), "2024-12-19T14:22:33.2-08:00");
/// assert_eq!(format!("{timestamp:.0}"), "2024-12-19T14:22:33-08:00");
/// assert_eq!(
///     format!("{timestamp:.9}"),
///     "2024-12-19T14:22:33.250000000-08:00"
/// );
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// The [`Eq`] implementation compares both the timestamp and the offset, so two
/// values that represent the same instant but were written with different
/// offsets are not equal. There is no [`Ord`] implementation, because such
/// values have no meaningful order. To order values, compare the instants
/// returned by [`timestamp`](Self::timestamp):
///
/// ```
/// # use rfc3339_jiff::Rfc3339Timestamp;
/// let pacific: Rfc3339Timestamp = "2024-12-19T14:22:33-08:00".parse()?;
/// let utc: Rfc3339Timestamp = "2024-12-19T22:22:33Z".parse()?;
/// assert_ne!(pacific, utc);
/// assert_eq!(pacific.timestamp(), utc.timestamp());
///
/// let later: Rfc3339Timestamp = "2024-12-19T14:22:34-08:00".parse()?;
/// assert!(utc.timestamp() < later.timestamp());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// If an [RFC 3339] timestamp is parsed and then displayed, the resulting text
/// will be semantically equivalent to the original, with [a few
/// exceptions](crate#properties):
///
/// ```
/// # use rfc3339_jiff::Rfc3339Timestamp;
/// // A second of 60 is displayed as 59, with the fraction preserved.
/// let leap: Rfc3339Timestamp = "2016-12-31T23:59:60.123Z".parse()?;
/// assert_eq!(leap.to_string(), "2016-12-31T23:59:59.123Z");
///
/// // Fractions smaller than a nanosecond are truncated.
/// let precise: Rfc3339Timestamp = "2021-04-01T10:52:37.1234567896Z".parse()?;
/// assert_eq!(precise.to_string(), "2021-04-01T10:52:37.123456789Z");
///
/// // -00:00 is displayed as Z.
/// let unknown_offset: Rfc3339Timestamp = "2021-04-01T10:52:37-00:00".parse()?;
/// assert_eq!(unknown_offset.to_string(), "2021-04-01T10:52:37Z");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// To create an `Rfc3339Timestamp` from jiff values, use
/// [`Rfc3339Timestamp::new`], or [`TryFrom`] on a [`ZonedDateTime`]. These
/// return an error if the value can't be expressed in [RFC 3339]:
///
/// ```
/// use jiff::{
///     Timestamp,
///     tz::{self, Offset, TimeZone},
/// };
/// use rfc3339_jiff::Rfc3339Timestamp;
///
/// let timestamp = Timestamp::from_second(1_734_646_953)?;
/// let value = Rfc3339Timestamp::new(timestamp, tz::offset(-8))?;
/// assert_eq!(value.to_string(), "2024-12-19T14:22:33-08:00");
///
/// let zdt = timestamp.to_zoned_datetime(TimeZone::fixed(tz::offset(-8)));
/// assert_eq!(Rfc3339Timestamp::try_from(&zdt)?, value);
///
/// // An RFC 3339 offset can only consist of hours and minutes,
/// // not seconds.
/// let offset = Offset::from_seconds(-8 * 3600 + 30)?;
/// assert!(Rfc3339Timestamp::new(timestamp, offset).is_err());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// An `Rfc3339Timestamp` can be converted into a [`jiff::Timestamp`] or a
/// [`ZonedDateTime`] using [`From`]:
///
/// ```
/// use jiff::{Timestamp, ZonedDateTime, tz};
/// use rfc3339_jiff::Rfc3339Timestamp;
///
/// let value: Rfc3339Timestamp = "2024-12-19T14:22:33-08:00".parse()?;
///
/// let timestamp: Timestamp = value.into();
/// assert_eq!(timestamp, Timestamp::from_second(1_734_646_953)?);
///
/// let zdt: ZonedDateTime = value.into();
/// assert_eq!(zdt.offset(), tz::offset(-8));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Serde support
///
/// With the `serde` feature enabled, `Rfc3339Timestamp` implements
/// [`Serialize`] and [`Deserialize`]. It is always serialized as a string, even
/// in binary formats.
///
/// To use this crate's `serde` support with plain `jiff` values, see the
/// [`crate::fmt::serde`] module.
///
/// [`Display`]: std::fmt::Display
/// [`Serialize`]: serde_core::Serialize
/// [`Deserialize`]: serde_core::Deserialize
/// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rfc3339Timestamp {
    timestamp: Timestamp,
    offset: Offset,
}

impl Rfc3339Timestamp {
    /// Creates a new value from an instant and an offset.
    ///
    /// Returns an error if the value cannot be expressed as an [RFC 3339]
    /// timestamp. For this to succeed:
    ///
    /// * The offset must be a whole number of minutes.
    /// * The offset must be less than 24 hours from UTC.
    /// * The year, as would be printed out by the [`Display`] implementation,
    ///   must be at least 0.
    ///
    /// # Examples
    ///
    /// Basic usage:
    ///
    /// ```
    /// use jiff::{Timestamp, tz};
    /// use rfc3339_jiff::Rfc3339Timestamp;
    ///
    /// let timestamp: Timestamp = "2024-12-19T22:22:33Z".parse()?;
    /// let value = Rfc3339Timestamp::new(timestamp, tz::offset(-8))?;
    /// assert_eq!(value.to_string(), "2024-12-19T14:22:33-08:00");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// An offset with a seconds part, such as New York's historical local mean
    /// time of `-04:56:02`, is rejected. Round the offset to a whole minute
    /// instead:
    ///
    /// ```
    /// use jiff::{Timestamp, Unit, tz::Offset};
    /// use rfc3339_jiff::Rfc3339Timestamp;
    ///
    /// let timestamp: Timestamp = "1880-01-01T00:00:00Z".parse()?;
    /// let local_mean_time = Offset::from_seconds(-(4 * 3600 + 56 * 60 + 2))?;
    ///
    /// Rfc3339Timestamp::new(timestamp, local_mean_time)
    ///     .expect_err("an offset with seconds is rejected");
    ///
    /// let rounded = local_mean_time.round(Unit::Minute)?;
    /// let value = Rfc3339Timestamp::new(timestamp, rounded)?;
    /// assert_eq!(value.to_string(), "1879-12-31T19:04:00-04:56");
    /// assert_eq!(value.timestamp(), timestamp);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// An offset of 24 hours or more is rejected. Use UTC instead:
    ///
    /// ```
    /// use jiff::{Timestamp, tz::Offset};
    /// use rfc3339_jiff::Rfc3339Timestamp;
    ///
    /// let timestamp: Timestamp = "2024-12-19T22:22:33Z".parse()?;
    /// Rfc3339Timestamp::new(timestamp, Offset::from_hours(25)?)
    ///     .expect_err("an offset of 25 hours is rejected");
    ///
    /// let value = Rfc3339Timestamp::new(timestamp, Offset::UTC)?;
    /// assert_eq!(value.to_string(), "2024-12-19T22:22:33Z");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// A timestamp whose year, in the given offset, is before 0 is rejected:
    ///
    /// ```
    /// use jiff::{Timestamp, tz::Offset};
    /// use rfc3339_jiff::Rfc3339Timestamp;
    ///
    /// let timestamp: Timestamp = "-000001-12-31T00:01:00Z".parse()?;
    ///
    /// let plus_23_59 = Offset::from_seconds(23 * 3600 + 59 * 60)?;
    /// let value = Rfc3339Timestamp::new(timestamp, plus_23_59)?;
    /// assert_eq!(value.to_string(), "0000-01-01T00:00:00+23:59");
    ///
    /// Rfc3339Timestamp::new(timestamp, Offset::UTC).expect_err("the year -1 is rejected");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// [`Display`]: fmt::Display
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    pub fn new(timestamp: Timestamp, offset: Offset) -> Result<Self, RangeError> {
        let offset_seconds = offset.seconds();
        // The range is checked first because the advice for an offset with a
        // seconds part is to round it to a whole minute. For an offset of 24
        // hours or more, the rounded offset would be rejected as well.
        if offset_seconds.unsigned_abs() >= 24 * 60 * 60 {
            return Err(RangeError::OffsetOutOfRange { offset });
        }
        if offset_seconds % 60 != 0 {
            return Err(RangeError::OffsetNotWholeMinutes { offset });
        }
        // We don't have to check for the year being above 9999, because
        // `Timestamp::MAX` is late on 9999-12-30 in UTC, and adding an offset
        // of under 24 hours can't reach the year 10000.
        let year = offset.to_datetime(timestamp).year();
        if year < 0 {
            return Err(RangeError::YearOutOfRange { year });
        }
        Ok(Self { timestamp, offset })
    }

    /// Returns the current system time as an `Rfc3339Timestamp` in UTC.
    ///
    /// # Panics
    ///
    /// Panics if the system clock is set to a time value outside of the range
    /// `0000-01-01T00:00:00Z..=9999-12-30T22:00:00.999999999Z`. The
    /// justification here is that it is reasonable to expect the system clock
    /// to be set to a somewhat sane, if imprecise, value.
    ///
    /// If you want to get the current time fallibly, use
    /// [`Timestamp::try_from`] with a [`std::time::SystemTime`] as input, and
    /// then [`Rfc3339Timestamp::new`].
    ///
    /// This may also panic when [`SystemTime::now`] itself panics, as
    /// described at [`Timestamp::now`].
    ///
    /// # Example
    ///
    /// ```
    /// use jiff::{Timestamp, tz::Offset};
    /// use rfc3339_jiff::Rfc3339Timestamp;
    ///
    /// let now = Rfc3339Timestamp::now_utc();
    /// assert_eq!(now.offset(), Offset::UTC);
    /// assert!(now.timestamp() > Timestamp::UNIX_EPOCH);
    /// ```
    ///
    /// [`SystemTime::now`]: std::time::SystemTime::now
    #[cfg(feature = "std")]
    pub fn now_utc() -> Self {
        Self::new(Timestamp::now(), Offset::UTC).expect("system time is valid")
    }

    // The parser calls this instead of `new` after validating all the
    // invariants upheld by the type.
    pub(crate) const fn from_parsed(timestamp: Timestamp, offset: Offset) -> Self {
        Self { timestamp, offset }
    }

    /// Returns the instant for this timestamp.
    ///
    /// # Examples
    ///
    /// ```
    /// use jiff::Timestamp;
    /// use rfc3339_jiff::Rfc3339Timestamp;
    ///
    /// let value: Rfc3339Timestamp = "2024-12-19T14:22:33-08:00".parse()?;
    /// assert_eq!(
    ///     value.timestamp(),
    ///     "2024-12-19T22:22:33Z".parse::<Timestamp>()?
    /// );
    ///
    /// // The instant can be in the year -1 in UTC.
    /// let value: Rfc3339Timestamp = "0000-01-01T00:00:00+23:59".parse()?;
    /// assert_eq!(value.timestamp().to_string(), "-000001-12-31T00:01:00Z");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn timestamp(self) -> Timestamp {
        self.timestamp
    }

    /// Returns the UTC offset.
    ///
    /// # Examples
    ///
    /// ```
    /// use jiff::tz::{self, Offset};
    /// use rfc3339_jiff::Rfc3339Timestamp;
    ///
    /// let value: Rfc3339Timestamp = "2024-12-19T14:22:33-08:00".parse()?;
    /// assert_eq!(value.offset(), tz::offset(-8));
    ///
    /// let value: Rfc3339Timestamp = "2024-12-19T22:22:33Z".parse()?;
    /// assert_eq!(value.offset(), Offset::UTC);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn offset(self) -> Offset {
        self.offset
    }

    /// Returns the datetime in the Gregorian calendar, as written with this
    /// value's UTC offset.
    ///
    /// The returned value does not include the UTC offset.
    ///
    /// # Examples
    ///
    /// ```
    /// use jiff::{civil, tz::TimeZone};
    /// use rfc3339_jiff::Rfc3339Timestamp;
    ///
    /// let value: Rfc3339Timestamp = "2024-12-19T14:22:33.25-08:00".parse()?;
    /// assert_eq!(
    ///     value.datetime(),
    ///     civil::date(2024, 12, 19).at(14, 22, 33, 250_000_000),
    /// );
    /// assert_eq!(
    ///     value
    ///         .timestamp()
    ///         .to_zoned_datetime(TimeZone::UTC)
    ///         .datetime(),
    ///     civil::date(2024, 12, 19).at(22, 22, 33, 250_000_000),
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn datetime(self) -> civil::DateTime {
        self.offset.to_datetime(self.timestamp)
    }

    /// Converts this value into a [`ZonedDateTime`].
    ///
    /// The time zone of the resulting value is the fixed offset that the timestamp
    /// was written with, i.e., there isn't any associated daylight saving
    /// information.
    ///
    /// # Examples
    ///
    /// ```
    /// use jiff::{
    ///     ToSpan,
    ///     tz::{self, TimeZone},
    /// };
    /// use rfc3339_jiff::Rfc3339Timestamp;
    ///
    /// let value: Rfc3339Timestamp = "2024-12-19T14:22:33-08:00".parse()?;
    /// let zdt = value.to_zoned_datetime();
    /// assert_eq!(zdt.timestamp(), value.timestamp());
    /// assert_eq!(zdt.time_zone(), &TimeZone::fixed(tz::offset(-8)));
    ///
    /// let later = zdt.checked_add(6.months())?;
    /// assert_eq!(later.to_string(), "2025-06-19T14:22:33-08:00[-08:00]");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn to_zoned_datetime(self) -> ZonedDateTime {
        self.timestamp
            .to_zoned_datetime(TimeZone::fixed(self.offset))
    }
}

impl fmt::Display for Rfc3339Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let precision = match f.precision() {
            None => Precision::Auto,
            // A value too large for a `u8` becomes 255, which the printer
            // clamps to 9 (like any count above 9).
            Some(digits) => Precision::Fixed(u8::try_from(digits).unwrap_or(u8::MAX)),
        };
        DateTimePrinter::new()
            .precision(precision)
            .print_rfc3339_timestamp(self, f)
    }
}

/// The `Debug` implementation prints out the same text as `Display`.
impl fmt::Debug for Rfc3339Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Rfc3339Timestamp {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        DEFAULT_DATETIME_PARSER.parse_rfc3339_timestamp(s)
    }
}

impl From<Rfc3339Timestamp> for Timestamp {
    fn from(value: Rfc3339Timestamp) -> Self {
        value.timestamp
    }
}

impl From<Rfc3339Timestamp> for ZonedDateTime {
    fn from(value: Rfc3339Timestamp) -> Self {
        value.to_zoned_datetime()
    }
}

/// The `TryFrom` implementation from [`ZonedDateTime`] uses the instant, and the
/// offset in effect at that instant. Daylight saving information is dropped.
impl TryFrom<&ZonedDateTime> for Rfc3339Timestamp {
    type Error = RangeError;

    fn try_from(value: &ZonedDateTime) -> Result<Self, Self::Error> {
        Self::new(value.timestamp(), value.offset())
    }
}

impl TryFrom<ZonedDateTime> for Rfc3339Timestamp {
    type Error = RangeError;

    fn try_from(value: ZonedDateTime) -> Result<Self, Self::Error> {
        Self::try_from(&value)
    }
}
