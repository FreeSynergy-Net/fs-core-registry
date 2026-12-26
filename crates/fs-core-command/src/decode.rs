//! The strict decoder of a command.
//!
//! Pattern: Parser - reads the fields in their one fixed order and refuses everything else.

use fs_core_value::{CheckedName, CommandWord, KIND_NAME_MAX, KindName, ModuleName, ProgramName};

use crate::fields::{FieldReader, NAME_MAX};
use crate::param::{KIND_LIST, KIND_TEXT};
use crate::{
    Command, CommandError, DOMAIN_TAG, FrontendName, LIMITS, Mode, Param, ParamList, ParamName,
    Target, WORKFLOW_NAME_MAX, WorkflowName,
};

fn bad<T, E>(result: Result<T, E>) -> Result<T, CommandError> {
    result.map_err(|_| CommandError::BadName)
}

fn target(r: &mut FieldReader<'_>) -> Result<Target, CommandError> {
    Ok(match r.byte()? {
        0 => Target::Word {
            module: bad(ModuleName::parse(r.text(NAME_MAX)?))?,
            word: bad(CommandWord::parse(r.text(NAME_MAX)?))?,
        },
        1 => Target::Object {
            kind: bad(KindName::parse(r.text(KIND_NAME_MAX)?))?,
            id: r.object_id()?,
        },
        2 => {
            let name = bad(ProgramName::parse(r.text(NAME_MAX)?))?;
            let present = r.byte()?;
            let text = r.text(NAME_MAX)?;
            let frontend = match (present, text.is_empty()) {
                (0, true) => None,
                (1, _) => Some(FrontendName::parse(text)?),
                _ => return Err(CommandError::BadPresence),
            };
            Target::Program { name, frontend }
        }
        3 => Target::Workflow {
            name: WorkflowName::parse(r.text(WORKFLOW_NAME_MAX)?)?,
        },
        _ => return Err(CommandError::UnknownTag),
    })
}

/// One list: a two-byte item count, checked before anything is allocated, then that many item fields.
fn list(r: &mut FieldReader<'_>) -> Result<ParamList, CommandError> {
    let count = r.take(2)?;
    let count = usize::from(u16::from_be_bytes([count[0], count[1]]));
    if count > LIMITS.list_items {
        return Err(CommandError::TooManyListItems);
    }
    let mut items = Vec::with_capacity(count);
    let mut total: usize = 0;
    for _ in 0..count {
        let bytes = r.field(LIMITS.item_bytes).map_err(|error| match error {
            CommandError::FieldTooLong => CommandError::ListItemTooLong,
            other => other,
        })?;
        if bytes.is_empty() {
            return Err(CommandError::ListItemEmpty);
        }
        total += bytes.len();
        if total > LIMITS.list_bytes {
            return Err(CommandError::ListTooLong);
        }
        let item = std::str::from_utf8(bytes).map_err(|_| CommandError::NotText)?;
        items.push(item.to_owned());
    }
    ParamList::new(items)
}

/// Read the canonical bytes of a command.
///
/// # Errors
/// Every reason in [`CommandError`]: wrong version or domain, truncation, an over-long field, text that is not UTF-8, an
/// unknown mode, tag or parameter kind, a bad presence byte, a bad name or id, unsorted or repeated parameters, a bound
/// breached (the whole command over 64 KiB is refused before any parameter is read), and trailing bytes. Bytes of
/// `fs-command/1` are refused as a wrong version.
pub fn decode(bytes: &[u8]) -> Result<Command, CommandError> {
    let mut r = FieldReader::new(bytes);
    r.tag(crate::VERSION, DOMAIN_TAG)?;
    if bytes.len() > LIMITS.command_bytes {
        return Err(CommandError::CommandTooLarge);
    }
    let mode = match r.byte()? {
        0 => Mode::Act,
        1 => Mode::Render,
        _ => return Err(CommandError::UnknownMode),
    };
    let target = target(&mut r)?;
    let count = r.take(2)?;
    let count = usize::from(u16::from_be_bytes([count[0], count[1]]));
    if count > LIMITS.params {
        return Err(CommandError::TooManyParams);
    }
    let mut params: Vec<(ParamName, Param)> = Vec::with_capacity(count);
    for _ in 0..count {
        let name = ParamName::parse(r.text(NAME_MAX)?)?;
        let value = match r.byte()? {
            KIND_TEXT => Param::Text(r.text(LIMITS.text_bytes)?.to_owned()),
            KIND_LIST => Param::List(list(&mut r)?),
            _ => return Err(CommandError::UnknownParamKind),
        };
        if let Some((last, _)) = params.last() {
            if *last == name {
                return Err(CommandError::DuplicateParam);
            }
            if *last > name {
                return Err(CommandError::UnsortedParams);
            }
        }
        params.push((name, value));
    }
    r.finish()?;
    Command::new(mode, target, params)
}
