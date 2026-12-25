//! The canonical encoder of a command.
//!
//! Pattern: Builder - writes the fields in their one fixed order.

use crate::fields::{NAME_MAX, write_field};

use fs_core_value::KIND_NAME_MAX;

use crate::{
    Command, CommandError, DOMAIN_TAG, MAX_VALUE, Mode, Target, VERSION, WORKFLOW_NAME_MAX,
};

/// The canonical bytes of a command: deterministic, so the same command always gives the same bytes.
///
/// # Errors
/// A field over its limit; a command built by `Command::new` never has one.
pub fn encode(command: &Command) -> Result<Vec<u8>, CommandError> {
    let mut out = vec![VERSION];
    write_field(&mut out, DOMAIN_TAG.as_bytes(), DOMAIN_TAG.len())?;
    out.push(match command.mode() {
        Mode::Act => 0,
        Mode::Render => 1,
    });
    match command.target() {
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
    let count = u16::try_from(command.params().len()).map_err(|_| CommandError::TooManyParams)?;
    out.extend_from_slice(&count.to_be_bytes());
    for (name, value) in command.params() {
        write_field(&mut out, name.as_str().as_bytes(), NAME_MAX)?;
        write_field(&mut out, value.as_bytes(), MAX_VALUE)?;
    }
    Ok(out)
}
