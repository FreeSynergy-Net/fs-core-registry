//! The list parameter, refused: unknown kinds, a bad list on the wire, the whole command cap and the old bytes. Pattern: Conformance rows PL-8 to PL-14.

use fs_core_command::{
    Command, CommandError, LIMITS, MAX_COMMAND_BYTES, Mode, Param, ParamList, ParamName, Target,
    VERSION, decode, encode,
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

fn with_parameter_bytes(params: &[u8]) -> Vec<u8> {
    expected(1, params)
}

/// PL-8: an unknown kind byte is refused.
#[test]
fn an_unknown_kind_byte_is_refused() {
    for kind in [2u8, 255] {
        let mut params = Vec::new();
        field(&mut params, b"a");
        params.push(kind);
        field(&mut params, b"1");
        assert_eq!(
            decode(&with_parameter_bytes(&params)),
            Err(CommandError::UnknownParamKind)
        );
    }
}

/// PL-9: on the wire an empty item, an item count over the limit, a long item and a long list are refused.
#[test]
fn the_wire_refuses_a_bad_list() {
    let wire = |texts: &[&[u8]], count: u16| {
        let mut params = Vec::new();
        field(&mut params, b"a");
        params.push(1);
        params.extend_from_slice(&count.to_be_bytes());
        for item in texts {
            field(&mut params, item);
        }
        with_parameter_bytes(&params)
    };
    assert_eq!(
        decode(&wire(&[b"a", b""], 2)),
        Err(CommandError::ListItemEmpty)
    );
    // a count of 65535 with no item behind it is refused on the count, before any allocation
    assert_eq!(
        decode(&wire(&[], 65535)),
        Err(CommandError::TooManyListItems)
    );
    assert_eq!(decode(&wire(&[], 257)), Err(CommandError::TooManyListItems));
    assert!(decode(&wire(&[], 0)).is_ok());
    let long = vec![b'x'; LIMITS.item_bytes + 1];
    assert_eq!(
        decode(&wire(&[&long], 1)),
        Err(CommandError::ListItemTooLong)
    );
    let full = vec![b'x'; LIMITS.item_bytes];
    let mut many: Vec<&[u8]> = vec![&full; LIMITS.list_bytes / LIMITS.item_bytes];
    assert!(decode(&wire(&many, 64)).is_ok());
    many.push(b"x");
    assert_eq!(decode(&wire(&many, 65)), Err(CommandError::ListTooLong));
    assert_eq!(decode(&wire(&[&[0xff]], 1)), Err(CommandError::NotText));
}

/// The parameters of a command of exactly `size` bytes: three lists at the byte bound, a fourth list that grows by whole
/// items, and a text that fills the rest.
fn params_of_size(size: usize) -> Vec<(ParamName, Param)> {
    let full = LIMITS.list_bytes / LIMITS.item_bytes;
    for tail in 0..full {
        let base = encode(&command(with_pad(full, tail, 0))).unwrap().len();
        let gap = size - base;
        if gap <= 700 {
            return with_pad(full, tail, gap);
        }
    }
    unreachable!("the lists reach the cap before the text is needed");
}

fn list_of(count: usize, size: usize) -> Param {
    Param::List(ParamList::new(vec!["x".repeat(size); count]).unwrap())
}

fn with_pad(full: usize, tail_items: usize, pad: usize) -> Vec<(ParamName, Param)> {
    let named = |name: &str, param| (ParamName::parse(name).unwrap(), param);
    vec![
        named("l1", list_of(full, LIMITS.item_bytes)),
        named("l2", list_of(full, LIMITS.item_bytes)),
        named("l3", list_of(full, LIMITS.item_bytes)),
        named("l4", list_of(tail_items, LIMITS.item_bytes)),
        named("pad", Param::Text("p".repeat(pad))),
    ]
}

/// PL-10: a command of exactly the cap encodes and decodes; one byte more is refused when the command is built and by decode.
#[test]
fn the_whole_command_cap_is_held_at_the_boundary() {
    assert_eq!(MAX_COMMAND_BYTES, 65536);
    assert_eq!(LIMITS.command_bytes, MAX_COMMAND_BYTES);
    let at_cap = command(params_of_size(MAX_COMMAND_BYTES));
    let bytes = encode(&at_cap).unwrap();
    assert_eq!(bytes.len(), MAX_COMMAND_BYTES);
    assert_eq!(decode(&bytes).unwrap(), at_cap);

    // One byte more cannot even be built: `Command::new` asks the same size function as `encode`, so no command exists that
    // `encode` would refuse.
    let over = Command::new(Mode::Act, word(), params_of_size(MAX_COMMAND_BYTES + 1));
    assert_eq!(over, Err(CommandError::CommandTooLarge));
    let mut long = bytes;
    long.push(0);
    assert_eq!(decode(&long), Err(CommandError::CommandTooLarge));
}

/// PL-11: bytes of the old form `fs-command/1` are refused as a wrong version, never read.
#[test]
fn bytes_of_the_old_form_are_refused() {
    let mut old = vec![1u8];
    field(&mut old, b"fs-command/1");
    old.extend_from_slice(&[0, 0]);
    field(&mut old, b"event");
    field(&mut old, b"create");
    old.extend_from_slice(&[0, 1]);
    field(&mut old, b"a");
    field(&mut old, b"1");
    assert_eq!(decode(&old), Err(CommandError::WrongVersion));
    // a cut of the old bytes, or any short input, never panics
    for cut in 0..old.len() {
        assert!(decode(&old[..cut]).is_err());
    }
}

/// PL-12: every new code has its own stable text.
#[test]
fn every_new_code_has_its_text() {
    let texts = [
        (CommandError::UnknownParamKind, "unknown parameter kind"),
        (CommandError::ListItemEmpty, "a list item is empty"),
        (CommandError::TooManyListItems, "too many list items"),
        (CommandError::ListItemTooLong, "a list item is too long"),
        (CommandError::ListTooLong, "a list is too long"),
        (CommandError::CommandTooLarge, "the command is too large"),
    ];
    for (code, text) in texts {
        assert_eq!(code.to_string(), text);
    }
}

/// PL-13: a cut of a list command at every point is refused.
#[test]
fn a_cut_of_a_list_command_is_refused() {
    let bytes = encode(&command(vec![list("a", &["x", "yy"]), text("b", "z")])).unwrap();
    for cut in 0..bytes.len() {
        assert!(decode(&bytes[..cut]).is_err(), "cut at {cut}");
    }
}

/// PL-14: the text value limit still holds beside lists, and a trailing byte after a list is refused.
#[test]
fn a_long_text_and_trailing_bytes_are_refused() {
    let long = Command::new(
        Mode::Act,
        word(),
        vec![text("a", &"x".repeat(LIMITS.text_bytes + 1))],
    );
    assert_eq!(long.unwrap_err(), CommandError::ParamValueTooLong);
    let mut bytes = encode(&command(vec![list("a", &["x"])])).unwrap();
    bytes.push(0);
    assert_eq!(decode(&bytes), Err(CommandError::TrailingBytes));
}

/// PL-15: a command that cannot be encoded cannot be built: 32 lists of 16 KiB each are refused by `Command::new`.
#[test]
fn a_command_over_the_cap_is_refused_when_built() {
    let big = vec!["x".repeat(LIMITS.item_bytes); LIMITS.list_bytes / LIMITS.item_bytes];
    let params: Vec<_> = (0..LIMITS.params)
        .map(|n| {
            (
                ParamName::parse(&format!("list-{n}")).unwrap(),
                Param::List(ParamList::new(big.clone()).unwrap()),
            )
        })
        .collect();
    assert_eq!(
        Command::new(Mode::Act, word(), params),
        Err(CommandError::CommandTooLarge)
    );
}
