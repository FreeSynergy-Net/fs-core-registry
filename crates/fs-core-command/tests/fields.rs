//! The public field reader and writer: every reason of the shared layout. Pattern: Conformance rows FR-1 to FR-6.

use fs_core_command::{CommandError, FieldReader, write_field};

const ID: &str = "01934f5e-7b3c-7a11-8c2d-123456789abc";

fn field_bytes(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    write_field(&mut out, text.as_bytes(), 64).unwrap();
    out
}

/// FR-1: a field is four big-endian length bytes and then the bytes; the reader takes it back and stops at the end.
#[test]
fn a_field_round_trips() {
    let bytes = field_bytes("abc");
    assert_eq!(bytes, [0, 0, 0, 3, b'a', b'b', b'c']);
    let mut reader = FieldReader::new(&bytes);
    assert_eq!(reader.text(64), Ok("abc"));
    assert_eq!(reader.finish(), Ok(()));
}

/// FR-2: a field over its limit is refused when written and when read, and nothing is written.
#[test]
fn a_field_over_its_limit_is_refused() {
    let mut out = Vec::new();
    assert_eq!(
        write_field(&mut out, b"abcd", 3),
        Err(CommandError::FieldTooLong)
    );
    assert_eq!(out.len(), 0);
    let bytes = field_bytes("abcd");
    assert_eq!(
        FieldReader::new(&bytes).field(3),
        Err(CommandError::FieldTooLong)
    );
}

/// FR-3: a cut inside the length, inside the field, or before a byte is refused as truncated.
#[test]
fn a_cut_is_truncated() {
    let bytes = field_bytes("abc");
    for cut in 0..bytes.len() {
        assert_eq!(
            FieldReader::new(&bytes[..cut]).field(64),
            Err(CommandError::Truncated),
            "cut at {cut}"
        );
    }
    assert_eq!(FieldReader::new(&[]).byte(), Err(CommandError::Truncated));
    assert_eq!(FieldReader::new(&[1]).take(2), Err(CommandError::Truncated));
}

/// FR-4: text that is not UTF-8 and bytes left over are refused.
#[test]
fn bad_text_and_trailing_bytes_are_refused() {
    let bytes = [0, 0, 0, 1, 0xff];
    assert_eq!(FieldReader::new(&bytes).text(8), Err(CommandError::NotText));
    let mut reader = FieldReader::new(&[1, 2]);
    reader.byte().unwrap();
    assert_eq!(reader.finish(), Err(CommandError::TrailingBytes));
}

/// FR-5: the start of a form checks the version and the domain tag, each with its own reason.
#[test]
fn the_start_of_a_form_checks_version_and_domain() {
    let mut good = vec![7];
    write_field(&mut good, b"x/1", 3).unwrap();
    assert_eq!(FieldReader::new(&good).tag(7, "x/1"), Ok(()));
    assert_eq!(
        FieldReader::new(&good).tag(1, "x/1"),
        Err(CommandError::WrongVersion)
    );
    assert_eq!(
        FieldReader::new(&good).tag(7, "y/1"),
        Err(CommandError::WrongDomain)
    );
}

/// FR-6: 16 bytes are an object id when they are a UUID of version 7, otherwise refused.
#[test]
fn an_object_id_is_sixteen_raw_bytes() {
    let raw: Vec<u8> = ID
        .replace('-', "")
        .as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    assert_eq!(FieldReader::new(&raw).object_id().unwrap().to_string(), ID);
    let mut not_v7 = raw.clone();
    not_v7[6] = 0x40;
    assert_eq!(
        FieldReader::new(&not_v7).object_id(),
        Err(CommandError::BadObjectId)
    );
    assert_eq!(
        FieldReader::new(&raw[..15]).object_id(),
        Err(CommandError::Truncated)
    );
}
