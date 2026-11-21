// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Helpers for `#[serde(with = "...")]` on plain [`jiff`] fields.
//!
//! The [`zoned_datetime`] module has helpers for [`jiff::ZonedDateTime`]
//! fields. Use [`zoned_datetime::required`] for a `ZonedDateTime` field, and
//! [`zoned_datetime::optional`] for an `Option<ZonedDateTime>` field:
//!
//! ```
//! use rfc3339_jiff::Rfc3339Timestamp;
//! use serde::Deserialize;
//!
//! #[derive(Deserialize)]
//! struct TestRun {
//!     started_at: Rfc3339Timestamp,
//!     #[serde(with = "rfc3339_jiff::fmt::serde::zoned_datetime::optional", default)]
//!     finished_at: Option<jiff::ZonedDateTime>,
//! }
//!
//! let run: TestRun = serde_json::from_str(r#"{"started_at": "2024-12-19T14:22:33-08:00"}"#)?;
//! assert_eq!(run.started_at.to_string(), "2024-12-19T14:22:33-08:00");
//! assert_eq!(run.finished_at, None);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

/// (De)serializes `ZonedDateTime` fields as RFC 3339 strings.
///
/// A deserialized value has a fixed-offset time zone, so arithmetic on it isn't
/// aware of daylight saving time.
pub mod zoned_datetime {
    use crate::{Rfc3339Timestamp, error::DisplayOffset};
    use core::fmt;
    use jiff::ZonedDateTime;
    use serde_core::{Deserialize, Deserializer, de, ser};

    /// (De)serializes a required `ZonedDateTime` as an [RFC 3339] timestamp.
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    pub mod required {
        use super::to_rfc3339_timestamp;
        use crate::Rfc3339Timestamp;
        use jiff::ZonedDateTime;
        use serde_core::{Deserialize, Deserializer, Serializer};

        /// Serializes a `ZonedDateTime` as an RFC 3339 string.
        ///
        /// Returns an error without writing anything if the value's offset or
        /// year can't be expressed in RFC 3339.
        ///
        /// # Examples
        ///
        /// ```
        /// use jiff::{
        ///     Timestamp,
        ///     tz::{Offset, TimeZone},
        /// };
        /// use rfc3339_jiff::fmt::{DateTimeParser, serde::zoned_datetime::required};
        /// use serde_json::{json, value::Serializer};
        ///
        /// let zdt = DateTimeParser::new().parse_zoned_datetime("2024-12-19T14:22:33-08:00")?;
        /// assert_eq!(
        ///     required::serialize(&zdt, Serializer)?,
        ///     json!("2024-12-19T14:22:33-08:00"),
        /// );
        ///
        /// let with_seconds = TimeZone::fixed(Offset::from_seconds(30)?);
        /// let zdt = Timestamp::UNIX_EPOCH.to_zoned_datetime(with_seconds);
        /// required::serialize(&zdt, Serializer)
        ///     .expect_err("an offset with a seconds part can't be written as RFC 3339");
        /// # Ok::<(), Box<dyn std::error::Error>>(())
        /// ```
        pub fn serialize<S: Serializer>(zdt: &ZonedDateTime, se: S) -> Result<S::Ok, S::Error> {
            let timestamp = to_rfc3339_timestamp::<S::Error>(zdt)?;
            se.collect_str(&timestamp)
        }

        /// Deserializes an RFC 3339 string into a `ZonedDateTime` with a
        /// fixed-offset time zone.
        ///
        /// # Examples
        ///
        /// ```
        /// use jiff::tz::{self, TimeZone};
        /// use rfc3339_jiff::fmt::serde::zoned_datetime::required;
        /// use serde_json::json;
        ///
        /// let zdt = required::deserialize(json!("2024-12-19T14:22:33-08:00"))?;
        /// assert_eq!(zdt.time_zone(), &TimeZone::fixed(tz::offset(-8)));
        /// # Ok::<(), Box<dyn std::error::Error>>(())
        /// ```
        pub fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<ZonedDateTime, D::Error> {
            Rfc3339Timestamp::deserialize(de).map(Rfc3339Timestamp::to_zoned_datetime)
        }
    }

    /// (De)serializes an optional `ZonedDateTime` as an [RFC 3339] timestamp.
    ///
    /// To treat missing fields as `None`, use with `#[serde(default)]`.
    ///
    /// [RFC 3339]: https://www.rfc-editor.org/info/rfc3339/
    pub mod optional {
        use super::{OptionalZonedDateTimeVisitor, to_rfc3339_timestamp};
        use jiff::ZonedDateTime;
        use serde_core::{Deserializer, Serializer};

        /// Serializes an `Option<ZonedDateTime>` as an RFC 3339 string.
        ///
        /// A `None` value is serialized with [`Serializer::serialize_none`],
        /// which is `null` in JSON.
        ///
        /// # Examples
        ///
        /// ```
        /// use rfc3339_jiff::fmt::{DateTimeParser, serde::zoned_datetime::optional};
        /// use serde_json::{Value, json, value::Serializer};
        ///
        /// let zdt = DateTimeParser::new().parse_zoned_datetime("2024-12-19T14:22:33-08:00")?;
        /// assert_eq!(
        ///     optional::serialize(&Some(zdt), Serializer)?,
        ///     json!("2024-12-19T14:22:33-08:00"),
        /// );
        /// assert_eq!(optional::serialize(&None, Serializer)?, Value::Null);
        /// # Ok::<(), Box<dyn std::error::Error>>(())
        /// ```
        pub fn serialize<S: Serializer>(
            zdt: &Option<ZonedDateTime>,
            se: S,
        ) -> Result<S::Ok, S::Error> {
            match zdt {
                // Use `serialize_some` rather than writing the string directly.
                // The two look the same in JSON, but not in binary formats
                // that mark the presence of an option.
                Some(zdt) => se.serialize_some(&to_rfc3339_timestamp::<S::Error>(zdt)?),
                None => se.serialize_none(),
            }
        }

        /// Deserializes an RFC 3339 string or null value into an
        /// `Option<ZonedDateTime>`.
        ///
        /// # Examples
        ///
        /// ```
        /// use jiff::tz;
        /// use rfc3339_jiff::fmt::serde::zoned_datetime::optional;
        /// use serde_json::{Value, json};
        ///
        /// let zdt = optional::deserialize(json!("2024-12-19T14:22:33-08:00"))?;
        /// assert_eq!(zdt.map(|zdt| zdt.offset()), Some(tz::offset(-8)));
        ///
        /// assert_eq!(optional::deserialize(Value::Null)?, None);
        /// # Ok::<(), Box<dyn std::error::Error>>(())
        /// ```
        pub fn deserialize<'de, D: Deserializer<'de>>(
            de: D,
        ) -> Result<Option<ZonedDateTime>, D::Error> {
            de.deserialize_option(OptionalZonedDateTimeVisitor)
        }
    }

    fn to_rfc3339_timestamp<E: ser::Error>(zdt: &ZonedDateTime) -> Result<Rfc3339Timestamp, E> {
        Rfc3339Timestamp::try_from(zdt).map_err(|error| {
            E::custom(format_args!(
                "cannot write {} with offset {} as RFC 3339: {error}",
                zdt.datetime(),
                DisplayOffset(zdt.offset()),
            ))
        })
    }

    struct OptionalZonedDateTimeVisitor;

    impl<'de> de::Visitor<'de> for OptionalZonedDateTimeVisitor {
        type Value = Option<ZonedDateTime>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("an RFC 3339 timestamp such as \"2024-12-19T14:22:33-08:00\", or nothing")
        }

        fn visit_some<D: Deserializer<'de>>(self, de: D) -> Result<Self::Value, D::Error> {
            Rfc3339Timestamp::deserialize(de).map(|value| Some(value.to_zoned_datetime()))
        }

        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        // Some self-describing formats, notably the buffered representation
        // that `#[serde(flatten)]` uses internally, represent an absent value
        // as unit rather than going through `deserialize_option`'s `None` case.
        // Treating unit the same as `None` makes this work with
        // `#[serde(flatten)]`. (This is also what jiff's own optional helpers
        // do.)
        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
    }
}
