//! The optional serde forms: round trips and refusals.
//!
//! Pattern: Conformance rows.
#![cfg(feature = "serde")]

use fs_core_value::{
    ChangeOrigin, FileRef, MediaType, ObjectId, PartyKind, PersonRef, Reference, Revision,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

const V7: &str = "0190f2c0-7b1e-7abc-8def-0123456789ab";
const V4: &str = "0190f2c0-7b1e-4abc-8def-0123456789ab";
const SHA: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";

/// The text of the error a refusal gives.
fn refused<T: DeserializeOwned>(json: &str) -> String {
    serde_json::from_str::<T>(json)
        .err()
        .expect("must be refused")
        .to_string()
}

fn round<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(value: &T, json: &str) {
    assert_eq!(serde_json::to_string(value).unwrap(), json);
    assert_eq!(&serde_json::from_str::<T>(json).unwrap(), value);
}

/// SR-1: an object id is its hyphenated lower-case text.
#[test]
fn sr1_object_id_round_trips() {
    let id: ObjectId = V7.parse().unwrap();
    round(&id, &format!("\"{V7}\""));
}

/// SR-2: a bad uuid, a version other than 7 and the nil id are refused with the problem key.
#[test]
fn sr2_object_id_refusals() {
    for bad in [
        "\"x\"",
        &format!("\"{V4}\""),
        "\"00000000-0000-0000-0000-000000000000\"",
        "7",
    ] {
        let text = refused::<ObjectId>(bad);
        assert!(
            text.contains("value-problem-bad-id") || bad == "7",
            "{bad}: {text}"
        );
    }
}

/// SR-3: a revision is a number; 0 and a negative number are refused.
#[test]
fn sr3_revision_round_trips_and_refuses_zero() {
    round(&Revision::first().next(), "2");
    assert!(refused::<Revision>("0").contains("value-problem-out-of-range"));
    assert!(refused::<Revision>("-1").contains("value-problem-out-of-range"));
    assert!(serde_json::from_str::<Revision>("\"1\"").is_err());
}

/// SR-4: a reference is its normal form; a relative one is refused, another spelling reads to the normal form.
#[test]
fn sr4_reference() {
    let reference = Reference::parse("https://example.org/a/b").unwrap();
    round(&reference, "\"https://example.org/a/b\"");
    let spelled: Reference = serde_json::from_str("\"HTTPS://Example.ORG/a/b\"").unwrap();
    assert_eq!(spelled, reference);
    assert!(refused::<Reference>("\"/a/b\"").contains("value-problem-not-absolute"));
    assert!(refused::<Reference>("\"\"").contains("value-problem-empty"));
    assert!(refused::<Reference>("\"x:\"").contains("value-problem-bad-uri"));
}

/// SR-5: a media type is lower case without parameters; a bad one is refused.
#[test]
fn sr5_media_type() {
    round(
        &MediaType::parse("text/markdown").unwrap(),
        "\"text/markdown\"",
    );
    assert!(refused::<MediaType>("\"text\"").contains("value-problem-bad-media-type"));
    assert!(refused::<MediaType>("\"\"").contains("value-problem-empty"));
}

/// SR-6: a person reference round trips with and without a frozen copy; a bad kind or a missing key is refused.
#[test]
fn sr6_person_ref() {
    let id = Reference::parse(&format!("urn:uuid:{V7}")).unwrap();
    let plain = PersonRef {
        id: id.clone(),
        kind: PartyKind::Person,
        frozen_copy: None,
    };
    round(
        &plain,
        &format!("{{\"id\":\"urn:uuid:{V7}\",\"kind\":\"person\",\"frozen_copy\":null}}"),
    );
    let frozen = PersonRef {
        id,
        kind: PartyKind::Group,
        frozen_copy: Some(V7.parse().unwrap()),
    };
    round(
        &frozen,
        &format!("{{\"id\":\"urn:uuid:{V7}\",\"kind\":\"group\",\"frozen_copy\":\"{V7}\"}}"),
    );
    let bad_kind = format!("{{\"id\":\"urn:uuid:{V7}\",\"kind\":\"robot\",\"frozen_copy\":null}}");
    assert!(refused::<PersonRef>(&bad_kind).contains("value-problem-not-in-list"));
    let relative = "{\"id\":\"a/b\",\"kind\":\"person\",\"frozen_copy\":null}";
    assert!(refused::<PersonRef>(relative).contains("value-problem-not-absolute"));
    let missing = format!("{{\"id\":\"urn:uuid:{V7}\",\"kind\":\"person\"}}");
    assert!(refused::<PersonRef>(&missing).contains("missing field"));
    let extra =
        format!("{{\"id\":\"urn:uuid:{V7}\",\"kind\":\"person\",\"frozen_copy\":null,\"x\":1}}");
    assert!(refused::<PersonRef>(&extra).contains("unknown field"));
    let twice = format!(
        "{{\"id\":\"urn:uuid:{V7}\",\"id\":\"urn:uuid:{V7}\",\"kind\":\"person\",\"frozen_copy\":null}}"
    );
    assert!(refused::<PersonRef>(&twice).contains("duplicate field"));
}

/// SR-7: a change origin round trips, also the one that tells nothing; a bad part is refused.
#[test]
fn sr7_change_origin() {
    round(
        &ChangeOrigin::untold(),
        "{\"person\":null,\"program\":null,\"instance\":null,\"device\":null}",
    );
    let origin = ChangeOrigin::new(
        Some(Reference::parse("https://example.org/p").unwrap()),
        "fs-notes",
        "main",
        "phone",
    )
    .unwrap();
    round(
        &origin,
        "{\"person\":\"https://example.org/p\",\"program\":\"fs-notes\",\"instance\":\"main\",\"device\":\"phone\"}",
    );
    let control = "{\"person\":null,\"program\":\"a\\nb\",\"instance\":null,\"device\":null}";
    assert!(refused::<ChangeOrigin>(control).contains("value-problem-character"));
    let long = format!(
        "{{\"person\":null,\"program\":\"{}\",\"instance\":null,\"device\":null}}",
        "a".repeat(256)
    );
    assert!(refused::<ChangeOrigin>(&long).contains("value-problem-too-long"));
    assert!(refused::<ChangeOrigin>("{\"person\":null}").contains("missing field"));
}

/// SR-8: a file reference round trips; a bad checksum, a bad media type or a bad iri is refused.
#[test]
fn sr8_file_ref() {
    let mut sha256 = [0_u8; 32];
    for (slot, value) in sha256.iter_mut().zip(0_u8..) {
        *slot = value;
    }
    let file = FileRef {
        iri: Reference::parse("https://example.org/f").unwrap(),
        sha256,
        media_type: MediaType::parse("image/png").unwrap(),
    };
    round(
        &file,
        &format!(
            "{{\"iri\":\"https://example.org/f\",\"sha256\":\"{SHA}\",\"media_type\":\"image/png\"}}"
        ),
    );
    let with = |sha: &str, media: &str, iri: &str| {
        format!("{{\"iri\":\"{iri}\",\"sha256\":\"{sha}\",\"media_type\":\"{media}\"}}")
    };
    let short = with(&SHA[1..], "image/png", "https://example.org/f");
    assert!(refused::<FileRef>(&short).contains("value-problem-out-of-range"));
    let upper = with(&SHA.to_uppercase(), "image/png", "https://example.org/f");
    assert!(refused::<FileRef>(&upper).contains("value-problem-character"));
    let not_hex = with(&SHA.replace('0', "g"), "image/png", "https://example.org/f");
    assert!(refused::<FileRef>(&not_hex).contains("value-problem-character"));
    assert!(
        refused::<FileRef>(&with(SHA, "png", "https://example.org/f"))
            .contains("value-problem-bad-media-type")
    );
    assert!(
        refused::<FileRef>(&with(SHA, "image/png", "f")).contains("value-problem-not-absolute")
    );
}
