// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

#![no_main]

use libfuzzer_sys::fuzz_target;
use rfc3339_jiff::{ParseErrorKind, Rfc3339Timestamp};

fuzz_target!(|data: &[u8]| {
    let Ok(input) = std::str::from_utf8(data) else {
        return;
    };

    match input.parse::<Rfc3339Timestamp>() {
        Ok(value) => {
            assert_eq!(
                Rfc3339Timestamp::new(value.timestamp(), value.offset()),
                Ok(value),
                "parsed value passes `new` for {input:?}"
            );
            assert_eq!(
                value.to_string().parse::<Rfc3339Timestamp>(),
                Ok(value),
                "Display output reads back for {input:?}"
            );
        }
        Err(error) => {
            assert_eq!(error.input(), input, "the error holds the whole input");
            let message = error.to_string();
            match error.kind() {
                ParseErrorKind::Malformed(malformed) => {
                    let offset = malformed.byte_offset();
                    assert!(
                        input.is_char_boundary(offset),
                        "byte offset {offset} is a char boundary in {input:?}"
                    );
                    assert_eq!(
                        message.ends_with("but the input ended"),
                        offset == input.len(),
                        "the message says the input ended only at its end, for {input:?}"
                    );
                }
                ParseErrorKind::InvalidField(invalid) => {
                    let valid_range = invalid.valid_range();
                    assert!(
                        !valid_range.contains(&invalid.value()),
                        "{} {} is outside its valid range {valid_range:?} for {input:?}",
                        invalid.field(),
                        invalid.value(),
                    );
                }
                ParseErrorKind::MissingTime
                | ParseErrorKind::MissingOffset
                | ParseErrorKind::AfterMaximum => {}
                // `ParseErrorKind` is non-exhaustive, so a wildcard arm is
                // required.
                kind => panic!(
                    "every error kind has assertions in this target, but found {kind:?} for \
                     {input:?}"
                ),
            }
        }
    }
});
