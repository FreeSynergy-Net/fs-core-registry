//! The list parameter: its checks, its bytes, every limit at its boundary and every new refusal. Pattern: Conformance rows PL-1 to PL-7.

use fs_core_command::{
    Command, CommandError, DOMAIN_TAG, LIMITS, Mode, Param, ParamList, ParamName, Target, VERSION,
    decode, encode,
};
use fs_core_value::{CheckedName, CommandWord, ModuleName};

fn word() -> Target {
    Target::Word {
        module: ModuleName::parse("event").unwrap(),
        word: CommandWord::parse("create").unwrap(),
    }
}

fn items(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

fn list(name: &str, texts: &[&str]) -> (ParamName, Param) {
    (
        ParamName::parse(name).unwrap(),
        Param::List(ParamList::new(items(texts)).unwrap()),
    )
}

fn text(name: &str, value: &str) -> (ParamName, Param) {
    (
        ParamName::parse(name).unwrap(),
        Param::Text(value.to_owned()),
    )
}

fn command(params: Vec<(ParamName, Param)>) -> Command {
    Command::new(Mode::Act, word(), params).unwrap()
}

fn field(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&u32::try_from(bytes.len()).unwrap().to_be_bytes());
    out.extend_from_slice(bytes);
}

/// The bytes of a word command `fs:event.create` written by hand: `params` are the already written parameters.
fn expected(count: u16, params: &[u8]) -> Vec<u8> {
    let mut out = vec![VERSION];
    field(&mut out, b"fs-command/2");
    out.extend_from_slice(&[0, 0]);
    field(&mut out, b"event");
    field(&mut out, b"create");
    out.extend_from_slice(&count.to_be_bytes());
    out.extend_from_slice(params);
    out
}

fn list_bytes(name: &str, texts: &[&str]) -> Vec<u8> {
    let mut out = Vec::new();
    field(&mut out, name.as_bytes());
    out.push(1);
    out.extend_from_slice(&u16::try_from(texts.len()).unwrap().to_be_bytes());
    for item in texts {
        field(&mut out, item.as_bytes());
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// The golden bytes up to the parameter count: version, domain tag, mode act, target word `event` `create`.
const HEAD: &str = concat!(
    "02",
    "0000000c",
    "66732d636f6d6d616e642f32",
    "00",
    "00",
    "00000005",
    "6576656e74",
    "00000006",
    "637265617465",
);

/// PL-1: a text-only command has the kind byte 0 before each value, and round trips.
#[test]
fn a_text_only_command_has_the_kind_byte_and_round_trips() {
    let built = command(vec![text("a", "1")]);
    let mut params = Vec::new();
    field(&mut params, b"a");
    params.push(0);
    field(&mut params, b"1");
    let bytes = encode(&built).unwrap();
    assert_eq!(bytes, expected(1, &params));
    assert_eq!(
        hex(&bytes),
        format!("{HEAD}0001{}", concat!("0000000161", "00", "0000000131")),
    );
    assert_eq!(decode(&bytes).unwrap(), built);
    assert_eq!(DOMAIN_TAG, "fs-command/2");
}

/// PL-2: a one-item list has the kind byte 1, a two-byte count and the item field.
#[test]
fn a_one_item_list_is_golden() {
    let built = command(vec![list("programs", &["a"])]);
    let bytes = encode(&built).unwrap();
    assert_eq!(bytes, expected(1, &list_bytes("programs", &["a"])));
    assert_eq!(
        hex(&bytes),
        format!(
            "{HEAD}0001{}",
            concat!("0000000870726f6772616d73", "01", "0001", "0000000161")
        ),
    );
    assert_eq!(decode(&bytes).unwrap(), built);
}

/// PL-3: the empty list is allowed, has its own bytes and differs from an absent parameter.
#[test]
fn the_empty_list_differs_from_absent() {
    let empty = command(vec![list("programs", &[])]);
    let absent = command(vec![]);
    let bytes = encode(&empty).unwrap();
    assert_eq!(bytes, expected(1, &list_bytes("programs", &[])));
    assert_eq!(
        hex(&bytes),
        format!(
            "{HEAD}0001{}",
            concat!("0000000870726f6772616d73", "01", "0000")
        ),
    );
    assert_ne!(bytes, encode(&absent).unwrap());
    let back = decode(&bytes).unwrap();
    assert_eq!(back, empty);
    assert_ne!(back, absent);
    assert!(matches!(&back.params()[0].1, Param::List(l) if l.is_empty()));
}

/// PL-4: three items in two orders give different bytes, and each order is kept.
#[test]
fn the_order_of_items_is_kept() {
    let one = command(vec![list("programs", &["a", "b", "c"])]);
    let two = command(vec![list("programs", &["c", "a", "b"])]);
    let (bytes_one, bytes_two) = (encode(&one).unwrap(), encode(&two).unwrap());
    assert_eq!(
        bytes_one,
        expected(1, &list_bytes("programs", &["a", "b", "c"]))
    );
    assert_eq!(
        bytes_two,
        expected(1, &list_bytes("programs", &["c", "a", "b"]))
    );
    assert_ne!(bytes_one, bytes_two);
    assert_eq!(decode(&bytes_one).unwrap(), one);
    assert_eq!(decode(&bytes_two).unwrap(), two);
    assert_eq!(
        hex(&bytes_one),
        format!(
            "{HEAD}0001{}",
            concat!(
                "0000000870726f6772616d73",
                "01",
                "0003",
                "0000000161",
                "0000000162",
                "0000000163"
            )
        ),
    );
}

/// PL-5: duplicate items are allowed; a text and a list sort together by name.
#[test]
fn duplicate_items_are_allowed_and_kinds_sort_by_name() {
    let built = command(vec![list("b", &["x", "x"]), text("a", "t")]);
    let names: Vec<&str> = built.params().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["a", "b"]);
    assert_eq!(decode(&encode(&built).unwrap()).unwrap(), built);
}

/// PL-6: each limit of a list passes at the limit and is refused one over, with its own code.
#[test]
fn each_list_limit_is_held_at_the_boundary() {
    let many = |count: usize| vec!["x".to_owned(); count];
    assert!(ParamList::new(many(LIMITS.list_items)).is_ok());
    assert_eq!(
        ParamList::new(many(LIMITS.list_items + 1)),
        Err(CommandError::TooManyListItems)
    );
    assert!(ParamList::new(vec!["x".repeat(LIMITS.item_bytes)]).is_ok());
    assert_eq!(
        ParamList::new(vec!["x".repeat(LIMITS.item_bytes + 1)]),
        Err(CommandError::ListItemTooLong)
    );
    // 64 items of 256 bytes are exactly 16384 bytes
    let full = vec!["x".repeat(LIMITS.item_bytes); LIMITS.list_bytes / LIMITS.item_bytes];
    assert!(ParamList::new(full.clone()).is_ok());
    let mut over = full;
    over.push("x".to_owned());
    assert_eq!(ParamList::new(over), Err(CommandError::ListTooLong));
}

/// PL-7: an empty item and an item with NUL are refused.
#[test]
fn an_empty_item_and_a_nul_item_are_refused() {
    assert_eq!(
        ParamList::new(items(&["a", ""])),
        Err(CommandError::ListItemEmpty)
    );
    assert_eq!(ParamList::new(items(&["a\0b"])), Err(CommandError::NotText));
}
