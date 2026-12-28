//! The answer of a call: golden bytes, round trips, refusals and the refusal codes. Pattern: Conformance rows AA-1 to AA-5.

use fs_core_command::{
    ANSWER_DOMAIN_TAG, AnswerError, AnswerValue, CodeWord, CommandAnswer, CommandError, FormatName,
    MAX_OUTPUT_TEXT, Refusal, RefusalCode, decode_answer, encode_answer,
};
use fs_core_value::{BasicType, ObjectId};

const ID: &str = "01934f5e-7b3c-7a11-8c2d-123456789abc";
const ID_HEX: &str = "01934f5e7b3c7a118c2d123456789abc";

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

fn id() -> ObjectId {
    ID.parse().unwrap()
}

fn refused(code: RefusalCode, detail: Option<&str>) -> CommandAnswer {
    CommandAnswer::Refused(Refusal {
        code,
        detail: detail.map(str::to_owned),
    })
}

fn answers() -> Vec<(CommandAnswer, String)> {
    let tag = format!("0100000013{}", hex(ANSWER_DOMAIN_TAG.as_bytes()));
    let reused = AnswerValue::new(BasicType::Choice, "reused").unwrap();
    vec![
        (CommandAnswer::Record(id()), format!("{tag}00{ID_HEX}")),
        (CommandAnswer::Object(id()), format!("{tag}01{ID_HEX}")),
        (
            CommandAnswer::Output(reused),
            format!("{tag}02000e{}{}", "00000006", hex(b"reused")),
        ),
        (
            refused(RefusalCode::WordUnknown, None),
            format!("{tag}030000000c776f72642d756e6b6e6f776e0000000000"),
        ),
        (
            refused(
                RefusalCode::FormatSyntax(FormatName::parse("markdown").unwrap()),
                Some("a"),
            ),
            format!(
                "{tag}030000000f{}0100000001{}",
                hex(b"markdown-syntax"),
                "61"
            ),
        ),
        (
            refused(
                RefusalCode::Door(CodeWord::parse("forbidden").unwrap()),
                None,
            ),
            format!("{tag}0300000009{}0000000000", hex(b"forbidden")),
        ),
    ]
}

#[test]
fn aa_1_golden_answers_and_round_trips() {
    for (answer, want) in answers() {
        let bytes = encode_answer(&answer).unwrap();
        assert_eq!(hex(&bytes), want);
        assert_eq!(decode_answer(&bytes).unwrap(), answer);
        for cut in 0..bytes.len() {
            assert!(decode_answer(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        let mut more = bytes;
        more.push(0);
        assert_eq!(
            decode_answer(&more),
            Err(AnswerError::Read(CommandError::TrailingBytes))
        );
    }
}

#[test]
fn aa_2_a_wrong_version_tag_or_basic_type_is_refused() {
    let good = unhex(&answers()[2].1);
    let mut bytes = good.clone();
    bytes[0] = 9;
    assert_eq!(
        decode_answer(&bytes),
        Err(AnswerError::Read(CommandError::WrongVersion))
    );
    let tag_at = 4 + ANSWER_DOMAIN_TAG.len() + 1;
    let mut bytes = good.clone();
    bytes[tag_at] = 7;
    assert_eq!(decode_answer(&bytes), Err(AnswerError::UnknownTag));
    let mut bytes = good.clone();
    bytes[tag_at + 2] = 0xff;
    assert_eq!(decode_answer(&bytes), Err(AnswerError::UnknownTag));
    let mut bytes = good;
    bytes[tag_at + 2] = 0;
    assert_eq!(decode_answer(&bytes), Err(AnswerError::UnknownTag));
}

#[test]
fn aa_3_a_detail_over_one_kib_is_refused() {
    let long = refused(RefusalCode::WordUnknown, Some(&"x".repeat(1025)));
    assert_eq!(encode_answer(&long), Err(AnswerError::DetailTooLong));
    let ok = refused(RefusalCode::WordUnknown, Some(&"x".repeat(1024)));
    assert!(decode_answer(&encode_answer(&ok).unwrap()).is_ok());
}

#[test]
fn aa_4_refusal_codes_read_back_as_written() {
    for text in [
        "word-unknown",
        "markdown-syntax",
        "html-fs-object-syntax",
        "forbidden",
    ] {
        assert_eq!(RefusalCode::parse(text).unwrap().as_text(), text);
    }
    assert!(matches!(
        RefusalCode::parse("markdown-syntax"),
        Ok(RefusalCode::FormatSyntax(_))
    ));
    assert!(matches!(
        RefusalCode::parse("forbidden"),
        Ok(RefusalCode::Door(_))
    ));
    assert!(RefusalCode::parse("Bad Code").is_err());
    assert!(RefusalCode::parse("-syntax").is_err());
}

#[test]
fn aa_5_an_output_is_bounded_and_never_of_the_unknown_kind() {
    assert_eq!(
        AnswerValue::new(BasicType::Unknown, "x"),
        Err(AnswerError::UnknownTag)
    );
    assert_eq!(
        AnswerValue::new(BasicType::Text, &"x".repeat(MAX_OUTPUT_TEXT + 1)),
        Err(AnswerError::Read(CommandError::FieldTooLong))
    );
    let value = AnswerValue::new(BasicType::Text, &"x".repeat(MAX_OUTPUT_TEXT)).unwrap();
    assert_eq!(value.kind(), BasicType::Text);
    assert_eq!(value.text().len(), MAX_OUTPUT_TEXT);
    let answer = CommandAnswer::Output(value);
    assert_eq!(
        decode_answer(&encode_answer(&answer).unwrap()).unwrap(),
        answer
    );
}

/// AA-6: the `Debug` of an output shows its kind and length and never its text (also inside an answer that holds it).
#[test]
fn aa6_the_debug_of_an_output_never_shows_the_text() {
    let value = AnswerValue::new(BasicType::Choice, "private words").unwrap();
    let shown = format!("{value:?}");
    assert!(shown.contains("Choice") && shown.contains("13"), "{shown}");
    assert!(!shown.contains("private"), "{shown}");
    let answer = CommandAnswer::Output(value);
    let shown = format!("{answer:?}");
    assert!(!shown.contains("private"), "{shown}");
}
