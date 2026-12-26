//! The canonical encoder of a command.
//!
//! Pattern: Builder - writes the fields in their one fixed order, after checking the whole size before allocating.

use crate::fields::{NAME_MAX, write_field};
use crate::param::{KIND_LIST, KIND_TEXT};

use fs_core_value::KIND_NAME_MAX;

use crate::{
    Command, CommandError, DOMAIN_TAG, LIMITS, Mode, Param, ParamName, Target, VERSION,
    WORKFLOW_NAME_MAX,
};

/// The bytes of a command up to the parameter count: the version, the domain tag, the mode and the target.
fn head(mode: Mode, target: &Target) -> Result<Vec<u8>, CommandError> {
    let mut out = vec![VERSION];
    write_field(&mut out, DOMAIN_TAG.as_bytes(), DOMAIN_TAG.len())?;
    out.push(match mode {
        Mode::Act => 0,
        Mode::Render => 1,
    });
    match target {
        Target::Word { module, word } => {
            out.push(0);
            write_field(&mut out, module.to_string().as_bytes(), NAME_MAX)?;
            write_field(&mut out, word.to_string().as_bytes(), NAME_MAX)?;
        }
        Target::Object { kind, id } => {
            out.push(1);
            write_field(&mut out, kind.to_string().as_bytes(), KIND_NAME_MAX)?;
            out.extend_from_slice(id.as_bytes());
        }
        Target::Program { name, frontend } => {
            out.push(2);
            write_field(&mut out, name.to_string().as_bytes(), NAME_MAX)?;
            out.push(u8::from(frontend.is_some()));
            let text = frontend
                .as_ref()
                .map_or_else(String::new, ToString::to_string);
            write_field(&mut out, text.as_bytes(), NAME_MAX)?;
        }
        Target::Workflow { name } => {
            out.push(3);
            write_field(&mut out, name.as_str().as_bytes(), WORKFLOW_NAME_MAX)?;
        }
    }
    Ok(out)
}

/// How many bytes one parameter takes: its name field, its kind byte and its value.
fn param_len(name: &ParamName, param: &Param) -> usize {
    let value = match param {
        Param::Text(text) => 4 + text.len(),
        Param::List(list) => {
            2 + list
                .items()
                .iter()
                .map(|item| 4 + item.len())
                .sum::<usize>()
        }
    };
    4 + name.as_str().len() + 1 + value
}

/// The size the canonical bytes of a command take, checked against the one cap. `Command::new` and `encode` both ask this one
/// function, so every command that can be built can be encoded.
///
/// # Errors
/// `CommandTooLarge` when the whole command would be over the cap; a target field over its limit.
pub(crate) fn encoded_size(command: &Command) -> Result<usize, CommandError> {
    let head_len = head(command.mode(), command.target())?.len();
    let total = head_len
        + 2
        + command
            .params()
            .iter()
            .map(|(name, param)| param_len(name, param))
            .sum::<usize>();
    if total > LIMITS.command_bytes {
        return Err(CommandError::CommandTooLarge);
    }
    Ok(total)
}

/// The canonical bytes of a command: deterministic, so the same command always gives the same bytes.
///
/// # Errors
/// `CommandTooLarge` when the whole command would be over 64 KiB (checked before anything big is allocated); a field
/// over its limit.
pub fn encode(command: &Command) -> Result<Vec<u8>, CommandError> {
    let mut out = head(command.mode(), command.target())?;
    let params = command.params();
    let total = encoded_size(command)?;
    out.reserve(total - out.len());
    let count = u16::try_from(params.len()).map_err(|_| CommandError::TooManyParams)?;
    out.extend_from_slice(&count.to_be_bytes());
    for (name, param) in params {
        write_field(&mut out, name.as_str().as_bytes(), NAME_MAX)?;
        match param {
            Param::Text(text) => {
                out.push(KIND_TEXT);
                write_field(&mut out, text.as_bytes(), LIMITS.text_bytes)?;
            }
            Param::List(list) => {
                out.push(KIND_LIST);
                let items =
                    u16::try_from(list.len()).map_err(|_| CommandError::TooManyListItems)?;
                out.extend_from_slice(&items.to_be_bytes());
                for item in list.items() {
                    write_field(&mut out, item.as_bytes(), LIMITS.item_bytes)?;
                }
            }
        }
    }
    Ok(out)
}
