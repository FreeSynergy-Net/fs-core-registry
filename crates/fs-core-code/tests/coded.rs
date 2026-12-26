//! Codes with typed parameters: seven rows (each is a mutant target).
use fs_core_code::{Code, Coded, ErrorCode, Param, message_key};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Demo {
    TooMuch,
    Zero,
}

impl ErrorCode for Demo {
    const PREFIX: &'static str = "demo-error-";
    const ALL: &'static [Self] = &[Self::TooMuch, Self::Zero];
    fn as_str(self) -> &'static str {
        match self {
            Self::TooMuch => "too-much",
            Self::Zero => "zero",
        }
    }
}

/// The message key is the prefix followed by the name, for the enum and for the erased code.
#[test]
fn message_key_is_prefix_and_name() {
    assert_eq!(message_key(Demo::TooMuch), "demo-error-too-much");
    assert_eq!(
        Coded::new(Demo::Zero).erase().message_key(),
        "demo-error-zero"
    );
}

/// Parameters keep the order they were added in, with their types.
#[test]
fn params_keep_order_and_type() {
    let c = Coded::new(Demo::TooMuch)
        .with_text("rule", "a.b")
        .with_number("limit", 10);
    let got: Vec<(&str, &Param)> = c.params().collect();
    assert_eq!(
        got,
        vec![
            ("rule", &Param::Text("a.b".to_owned())),
            ("limit", &Param::Number(10))
        ]
    );
    assert_eq!(c.code(), Demo::TooMuch);
}

/// Erasing the enum loses nothing: prefix, name and parameters are the same; `From` does the same.
#[test]
fn erase_loses_nothing() {
    let c = Coded::new(Demo::TooMuch)
        .with_number("limit", 10)
        .with_text("x", "y");
    let code: Code = c.clone().erase();
    assert_eq!(code.prefix, "demo-error-");
    assert_eq!(code.name, "too-much");
    assert_eq!(
        code.params,
        vec![
            ("limit".to_owned(), Param::Number(10)),
            ("x".to_owned(), Param::Text("y".to_owned())),
        ]
    );
    assert_eq!(Code::from(c.clone()), c.erase());
}

/// `param` finds the first parameter with the key and nothing for an unknown key.
#[test]
fn param_finds_the_first() {
    let code = Coded::new(Demo::Zero)
        .with_text("k", "first")
        .with_text("k", "second")
        .erase();
    assert_eq!(code.param("k"), Some(&Param::Text("first".to_owned())));
    assert_eq!(code.param("none"), None);
}

/// The log text: key alone, or key with the parameters in order; numbers and texts alike.
#[test]
fn display_is_a_log_text() {
    assert_eq!(
        Coded::new(Demo::Zero).erase().to_string(),
        "demo-error-zero"
    );
    let code = Coded::new(Demo::TooMuch)
        .with_text("rule", "a.b")
        .with_number("limit", 10)
        .erase();
    assert_eq!(
        code.to_string(),
        "demo-error-too-much (rule=\"a.b\", limit=10)"
    );
}

/// The catalog lists every code once, names are kebab case.
#[test]
fn all_lists_every_code_once() {
    assert_eq!(Demo::ALL.len(), 2);
    assert!(Demo::ALL.iter().all(|c| {
        c.as_str()
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b == b'-')
    }));
}

/// `with_param` adds a parameter of either kind unchanged, at the end.
#[test]
fn with_param_adds_unchanged() {
    let code = Coded::new(Demo::Zero)
        .with_param("a", Param::Number(1))
        .with_param("b", Param::Text("t".to_owned()))
        .erase();
    assert_eq!(code.param("a"), Some(&Param::Number(1)));
    assert_eq!(
        code.params[1],
        ("b".to_owned(), Param::Text("t".to_owned()))
    );
}

/// CD-8: a text parameter or a key with control characters, Unicode format characters or separators never writes a second line,
/// a fake parameter or a hidden part into a log: they appear as `\u{..}` escapes, a text value is quoted with the backslash and
/// the quote escaped (so a written backslash-n and an escaped newline differ), and ordinary text (accents, other scripts) is
/// unchanged.
#[test]
fn display_escapes_what_changes_the_shape_of_a_line() {
    let code = Coded::new(Demo::TooMuch)
        .with_text(
            "rule",
            "a\nFAKE\r\u{1b}[31m\0\u{202e}x\u{200b}\u{2028}\u{600}\u{e0041}",
        )
        .with_text("k,ey= (x)", "größe-日本")
        .with_text("t", "a\", k=\"v\") \\n")
        .erase();
    let shown = code.to_string();
    assert!(
        !shown.chars().any(|c| c.is_control()
            || matches!(
                c,
                '\u{202e}' | '\u{200b}' | '\u{2028}' | '\u{600}' | '\u{e0041}'
            )),
        "{shown:?}"
    );
    assert_eq!(
        shown,
        concat!(
            "demo-error-too-much (rule=\"a\\u{a}FAKE\\u{d}\\u{1b}[31m\\u{0}\\u{202e}x\\u{200b}\\u{2028}\\u{600}\\u{e0041}\", ",
            "k\\u{2c}ey\\u{3d}\\u{20}\\u{28}x\\u{29}=\"größe-日本\", ",
            "t=\"a\\\", k=\\\"v\\\") \\\\n\")"
        )
    );
}
