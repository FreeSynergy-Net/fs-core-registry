//! The command: building, bounds, order independence, target text, round trips and golden bytes. Pattern: Conformance rows CM-1 to CM-13.

use fs_core_command::{
    Command, CommandError, DOMAIN_TAG, FrontendName, LIMITS, Mode, Param, ParamName, Target,
    VERSION, WorkflowName, decode, encode,
};
use fs_core_value::{CheckedName, CommandWord, KindName, ModuleName, ObjectId, ProgramName};

const ID: &str = "01934f5e-7b3c-7a11-8c2d-123456789abc";

fn param(name: &str, value: &str) -> (ParamName, Param) {
    (
        ParamName::parse(name).unwrap(),
        Param::Text(value.to_owned()),
    )
}

fn word() -> Target {
    Target::Word {
        module: ModuleName::parse("event").unwrap(),
        word: CommandWord::parse("create").unwrap(),
    }
}

fn object() -> Target {
    Target::Object {
        kind: KindName::parse("Task").unwrap(),
        id: ID.parse::<ObjectId>().unwrap(),
    }
}

fn program(frontend: Option<&str>) -> Target {
    Target::Program {
        name: ProgramName::parse("calendars").unwrap(),
        frontend: frontend.map(|f| FrontendName::parse(f).unwrap()),
    }
}

fn workflow() -> Target {
    Target::Workflow {
        name: WorkflowName::parse("weekly-review").unwrap(),
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

fn names(command: &Command) -> Vec<&str> {
    command.params().iter().map(|(n, _)| n.as_str()).collect()
}

/// CM-1: params are sorted on build.
#[test]
fn params_are_sorted_on_build() {
    let command = Command::new(
        Mode::Act,
        word(),
        vec![param("zeta", "1"), param("alpha", "2"), param("mid", "3")],
    )
    .unwrap();
    assert_eq!(names(&command), ["alpha", "mid", "zeta"]);
}

/// CM-2: a duplicate name is refused.
#[test]
fn a_duplicate_name_is_refused() {
    let result = Command::new(Mode::Act, word(), vec![param("a", "1"), param("a", "2")]);
    assert_eq!(result.unwrap_err(), CommandError::DuplicateParam);
}

/// CM-3: thirty two params pass and thirty three are refused.
#[test]
fn thirty_two_params_pass_and_thirty_three_are_refused() {
    let many = |count: usize| -> Vec<(ParamName, Param)> {
        (0..count)
            .map(|i| param(&format!("p{i:02}x"), "v"))
            .collect()
    };
    assert_eq!(LIMITS.params, 32);
    assert!(Command::new(Mode::Act, word(), many(32)).is_ok());
    assert_eq!(
        Command::new(Mode::Act, word(), many(33)).unwrap_err(),
        CommandError::TooManyParams
    );
}

/// CM-4: a value of 1024 bytes passes and 1025 is refused.
#[test]
fn a_value_of_1024_bytes_passes_and_1025_is_refused() {
    assert_eq!(LIMITS.text_bytes, 1024);
    let value = |len: usize| vec![param("a", &"x".repeat(len))];
    assert!(Command::new(Mode::Act, word(), value(1024)).is_ok());
    assert_eq!(
        Command::new(Mode::Act, word(), value(1025)).unwrap_err(),
        CommandError::ParamValueTooLong
    );
}

/// CM-5: a value is any utf8 text.
#[test]
fn a_value_is_any_utf8_text() {
    let text = "tab\t \u{e4}\u{1f600} \u{0} line\nend";
    let command = Command::new(Mode::Render, word(), vec![param("a", text)]).unwrap();
    assert_eq!(decode(&encode(&command).unwrap()).unwrap(), command);
}

/// The longest target text the checked names can make is about 150 bytes, so the 2 KiB ceiling is a guard no built
/// command can reach; the constant and the real maximum are pinned here, the refusal itself needs no input.
/// CM-6: the target text ceiling lies above every checked target.
#[test]
fn the_target_text_ceiling_lies_above_every_checked_target() {
    assert_eq!(LIMITS.target_text_bytes, 2048);
    let kind = KindName::parse(&"K".repeat(64)).unwrap();
    let longest = Target::Object {
        kind,
        id: ID.parse().unwrap(),
    };
    let command = Command::new(Mode::Act, longest, vec![]).unwrap();
    assert_eq!(command.target_text().len(), 10 + 64 + 1 + 36);
}

/// CM-7: the same command from two orders gives identical bytes.
#[test]
fn the_same_command_from_two_orders_gives_identical_bytes() {
    let one = vec![param("b", "2"), param("a", "1"), param("c", "\u{e4}")];
    let two = vec![param("c", "\u{e4}"), param("a", "1"), param("b", "2")];
    let a = encode(&Command::new(Mode::Act, word(), one).unwrap()).unwrap();
    let b = encode(&Command::new(Mode::Act, word(), two).unwrap()).unwrap();
    assert_eq!(a, b);
}

/// CM-8: the target text of each kind.
#[test]
fn the_target_text_of_each_kind() {
    let text = |t| {
        Command::new(Mode::Act, t, vec![param("a", "1")])
            .unwrap()
            .target_text()
    };
    assert_eq!(text(word()), "fs:event.create");
    assert_eq!(text(object()), format!("fs:object/Task/{ID}"));
    assert_eq!(text(program(None)), "fs:program/calendars");
    assert_eq!(
        text(program(Some("compact"))),
        "fs:program/calendars?frontend=compact"
    );
    assert_eq!(text(workflow()), "fs:workflow/weekly-review");
}

/// CM-9: every kind round trips in both modes.
#[test]
fn every_kind_round_trips_in_both_modes() {
    for mode in [Mode::Act, Mode::Render] {
        for target in [
            word(),
            object(),
            program(None),
            program(Some("compact")),
            workflow(),
        ] {
            let command =
                Command::new(mode, target, vec![param("b", ""), param("a", "x y")]).unwrap();
            let bytes = encode(&command).unwrap();
            assert_eq!(bytes[0], VERSION);
            assert_eq!(decode(&bytes).unwrap(), command);
        }
    }
    assert_eq!(DOMAIN_TAG, "fs-command/2");
}

fn golden(mode: Mode, target: Target) -> String {
    let params = vec![param("name", "\u{e4}b"), param("a", "1")];
    hex(&encode(&Command::new(mode, target, params).unwrap()).unwrap())
}
/// CM-10: golden word.
#[test]
fn golden_word() {
    assert_eq!(golden(Mode::Act, word()), GOLDEN_WORD);
}
/// CM-11: golden object.
#[test]
fn golden_object() {
    assert_eq!(golden(Mode::Render, object()), GOLDEN_OBJECT);
}
/// CM-12: golden program.
#[test]
fn golden_program() {
    assert_eq!(golden(Mode::Act, program(Some("compact"))), GOLDEN_PROGRAM);
}
/// CM-13: golden workflow.
#[test]
fn golden_workflow() {
    assert_eq!(golden(Mode::Render, workflow()), GOLDEN_WORKFLOW);
}
const GOLDEN_WORD: &str = "020000000c66732d636f6d6d616e642f320000000000056576656e740000000663726561746500020000000161000000000131000000046e616d650000000003c3a462";
const GOLDEN_OBJECT: &str = "020000000c66732d636f6d6d616e642f320101000000045461736b01934f5e7b3c7a118c2d123456789abc00020000000161000000000131000000046e616d650000000003c3a462";
const GOLDEN_PROGRAM: &str = "020000000c66732d636f6d6d616e642f3200020000000963616c656e646172730100000007636f6d7061637400020000000161000000000131000000046e616d650000000003c3a462";
const GOLDEN_WORKFLOW: &str = "020000000c66732d636f6d6d616e642f3201030000000d7765656b6c792d72657669657700020000000161000000000131000000046e616d650000000003c3a462";
