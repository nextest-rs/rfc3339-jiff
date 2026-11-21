// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use jiff::{
    Timestamp, ZonedDateTime,
    tz::{Offset, TimeZone},
};
use rfc3339_jiff::Rfc3339Timestamp;
use serde::{
    Deserialize, Serialize,
    de::value::{BytesDeserializer, Error},
};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Event {
    #[serde(with = "rfc3339_jiff::fmt::serde::zoned_datetime::required")]
    started_at: ZonedDateTime,
    #[serde(default, with = "rfc3339_jiff::fmt::serde::zoned_datetime::optional")]
    finished_at: Option<ZonedDateTime>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Flattened {
    name: String,
    #[serde(flatten)]
    times: OptionalOnly,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct OptionalOnly {
    #[serde(default, with = "rfc3339_jiff::fmt::serde::zoned_datetime::optional")]
    finished_at: Option<ZonedDateTime>,
}

fn to_cbor<T: Serialize>(value: &T) -> Vec<u8> {
    let mut out = Vec::new();
    ciborium::into_writer(value, &mut out).expect("CBOR serialization succeeds");
    out
}

#[test]
fn newtype_json() {
    let value = "2021-04-01T10:52:37.5-08:00"
        .parse::<Rfc3339Timestamp>()
        .expect("valid");
    let json = serde_json::to_string(&value).expect("serializes");
    assert_eq!(json, "\"2021-04-01T10:52:37.5-08:00\"");
    let back: Rfc3339Timestamp = serde_json::from_str(&json).expect("deserializes");
    assert_eq!(back, value);
}

#[test]
fn newtype_json_errors() {
    let error = serde_json::from_str::<Rfc3339Timestamp>("\"2021-04-01T10:52:37-0800\"")
        .expect_err("invalid offset is rejected");
    assert!(
        error.to_string().contains(
            "invalid RFC 3339 timestamp \"2021-04-01T10:52:37-0800\": expected `:` between the \
             offset's hours and minutes at byte offset 22, found '0'"
        ),
        "error has the input and the reason: {error}"
    );

    let error = serde_json::from_str::<Rfc3339Timestamp>("42").expect_err("a number is rejected");
    assert!(
        error.to_string().contains("an RFC 3339 timestamp such as"),
        "error uses the expecting message: {error}"
    );
}

#[test]
fn newtype_cbor() {
    let value = "2021-04-01T10:52:37Z"
        .parse::<Rfc3339Timestamp>()
        .expect("valid");
    let bytes = to_cbor(&value);
    let back: Rfc3339Timestamp = ciborium::from_reader(bytes.as_slice()).expect("deserializes");
    assert_eq!(back, value);
}

// Ensure that formats that produce bytes work.
#[test]
fn newtype_from_bytes() {
    let value = "2021-04-01T10:52:37Z"
        .parse::<Rfc3339Timestamp>()
        .expect("valid");
    let back =
        Rfc3339Timestamp::deserialize(BytesDeserializer::<Error>::new(b"2021-04-01T10:52:37Z"))
            .expect("deserializes from bytes");
    assert_eq!(back, value);

    let error = Rfc3339Timestamp::deserialize(BytesDeserializer::<Error>::new(&[0xff, 0xfe]))
        .expect_err("invalid UTF-8 is rejected");
    assert!(
        error.to_string().contains("an RFC 3339 timestamp such as"),
        "error uses the expecting message: {error}"
    );
}

#[test]
fn zoned_datetime_json() {
    let event = Event {
        started_at: "2021-04-01T10:52:37-08:00"
            .parse::<Rfc3339Timestamp>()
            .expect("valid")
            .to_zoned_datetime(),
        finished_at: Some(
            "2021-04-01T11:00:00.25Z"
                .parse::<Rfc3339Timestamp>()
                .expect("valid")
                .to_zoned_datetime(),
        ),
    };
    let json = serde_json::to_string(&event).expect("serializes");
    assert_eq!(
        json,
        r#"{"started_at":"2021-04-01T10:52:37-08:00","finished_at":"2021-04-01T11:00:00.25Z"}"#
    );
    let back: Event = serde_json::from_str(&json).expect("deserializes");
    assert_eq!(back, event);

    let event = Event {
        started_at: "2021-04-01T10:52:37Z"
            .parse::<Rfc3339Timestamp>()
            .expect("valid")
            .to_zoned_datetime(),
        finished_at: None,
    };
    let json = serde_json::to_string(&event).expect("serializes");
    assert_eq!(
        json,
        r#"{"started_at":"2021-04-01T10:52:37Z","finished_at":null}"#
    );
    assert_eq!(
        serde_json::from_str::<Event>(&json).expect("deserializes"),
        event
    );

    let missing: Event =
        serde_json::from_str(r#"{"started_at":"2021-04-01T10:52:37Z"}"#).expect("deserializes");
    assert_eq!(missing.finished_at, None);

    serde_json::from_str::<Event>(r#"{"started_at":12}"#).expect_err("a number is rejected");
    serde_json::from_str::<Event>(r#"{"started_at":"2021-04-01"}"#)
        .expect_err("a date alone is rejected");
}

#[test]
fn zoned_datetime_flatten() {
    let value: Flattened = serde_json::from_str(r#"{"name":"run"}"#).expect("deserializes");
    assert_eq!(value.times.finished_at, None);

    let value: Flattened =
        serde_json::from_str(r#"{"name":"run","finished_at":null}"#).expect("deserializes");
    assert_eq!(value.times.finished_at, None);

    let value: Flattened =
        serde_json::from_str(r#"{"name":"run","finished_at":"2021-04-01T10:52:37Z"}"#)
            .expect("deserializes");
    assert_eq!(
        value.times.finished_at,
        Some(
            "2021-04-01T10:52:37Z"
                .parse::<Rfc3339Timestamp>()
                .expect("valid")
                .to_zoned_datetime()
        )
    );
}

#[test]
fn zoned_datetime_cbor() {
    for finished_at in [
        None,
        Some(
            "2021-04-01T11:00:00+05:30"
                .parse::<Rfc3339Timestamp>()
                .expect("valid")
                .to_zoned_datetime(),
        ),
    ] {
        let event = Event {
            started_at: "2021-04-01T10:52:37-08:00"
                .parse::<Rfc3339Timestamp>()
                .expect("valid")
                .to_zoned_datetime(),
            finished_at,
        };
        let back: Event = ciborium::from_reader(to_cbor(&event).as_slice()).expect("deserializes");
        assert_eq!(back, event);
    }
}

#[test]
fn zoned_datetime_serialize_error() {
    let lmt = Offset::from_seconds(-(4 * 3600 + 56 * 60 + 2)).expect("valid offset");
    let event = Event {
        started_at: Timestamp::UNIX_EPOCH.to_zoned_datetime(TimeZone::fixed(lmt)),
        finished_at: None,
    };
    let error = serde_json::to_string(&event).expect_err("the offset has a seconds part");
    let expected = "cannot write 1969-12-31T19:03:58 with offset -04:56:02 as RFC 3339: offset \
                    -04:56:02 has a seconds part, but an RFC 3339 offset has only hours and \
                    minutes; round the offset to a whole minute, or convert the value to UTC";
    assert_eq!(error.to_string(), expected);

    let event = Event {
        started_at: Timestamp::UNIX_EPOCH.to_zoned_datetime(TimeZone::UTC),
        finished_at: Some(Timestamp::UNIX_EPOCH.to_zoned_datetime(TimeZone::fixed(lmt))),
    };
    let error = serde_json::to_string(&event).expect_err("the optional offset has a seconds part");
    assert_eq!(error.to_string(), expected);
}
