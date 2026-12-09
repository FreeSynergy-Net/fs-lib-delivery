//! The rules an answer and a version keep, whoever makes them.
//!
//! Pattern: Specification – each rule at its edge.

use std::num::NonZeroU32;

use super::*;

#[test]
fn an_answer_never_holds_more_than_was_asked() {
    let asked = ByteRange::new(7, NonZeroU32::new(4).unwrap()).unwrap();
    for length in 0..=4 {
        let answer = RangeAnswer::within(asked, vec![1; length], None).unwrap();
        assert_eq!(answer.as_bytes().len(), length);
    }
    let error = RangeAnswer::within(asked, vec![1; 5], None).unwrap_err();
    assert_eq!(error.code(), DeliveryCode::TooManyBytes);
}

#[test]
fn a_version_is_what_a_header_can_hold() {
    let longest = "a".repeat(256);
    for wire in [
        "\"v1\"",
        "W/\"x\"",
        "Wed, 09 Dec 2026 01:00:00 GMT",
        &longest,
    ] {
        let version = DataVersion::parse(wire).unwrap();
        assert_eq!(version.as_wire(), wire);
        assert_eq!(format!("{version:?}"), "DataVersion(..)");
    }
    let long = "a".repeat(257);
    for wire in ["", &long, "a\nb", "a\tb", "a\u{7f}", "\u{0}", "ä"] {
        let error = DataVersion::parse(wire).unwrap_err();
        assert_eq!(error.code(), DeliveryCode::DataVersion, "{wire:?}");
    }
}
