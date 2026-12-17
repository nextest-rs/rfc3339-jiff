// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::Rfc3339Timestamp;
use core::{fmt, str};
use serde_core::{Deserialize, Deserializer, Serialize, Serializer, de};

impl Serialize for Rfc3339Timestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Rfc3339Timestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(Rfc3339TimestampVisitor)
    }
}

struct Rfc3339TimestampVisitor;

impl de::Visitor<'_> for Rfc3339TimestampVisitor {
    type Value = Rfc3339Timestamp;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an RFC 3339 timestamp such as \"2024-12-19T14:22:33-08:00\"")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        value.parse().map_err(E::custom)
    }

    // Some binary formats hand strings over as bytes, so we accept bytes
    // here. jiff's visitors do the same.
    fn visit_bytes<E: de::Error>(self, value: &[u8]) -> Result<Self::Value, E> {
        let value = str::from_utf8(value)
            .map_err(|_| E::invalid_value(de::Unexpected::Bytes(value), &self))?;
        self.visit_str(value)
    }
}
