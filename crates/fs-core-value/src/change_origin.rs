//! `ChangeOrigin`: who and where a change came from (person, program, instance, device).
//!
//! Pattern: Value Object (private fields, parsed once at the edge). An origin that tells nothing is
//! [`ChangeOrigin::untold`]: it names nobody and takes nothing, so no caller can put a person into it.

use crate::ValueProblem;
use crate::reference::Reference;
use crate::text_line::one_line;

/// Longest program id, instance or device key, in characters.
const PART_MAX: usize = 255;

/// Where a change came from: the person of the connection, the program (a program id), its instance and the device. Every
/// part may be missing (a single place, a mesh, no server needed), but a part that is there is one checked line.
///
/// There is no `Default`: losing the origin must be said with [`ChangeOrigin::untold`], never by a silent `default()`.
///
/// ```compile_fail,E0599
/// let nobody = fs_core_value::ChangeOrigin::default();
/// ```
///
/// The fields are private: an origin is made by [`ChangeOrigin::new`] (parsed once) and then only read.
///
/// ```compile_fail,E0616
/// fn forge(origin: &mut fs_core_value::ChangeOrigin) {
///     origin.person = None;
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ChangeOrigin {
    person: Option<Reference>,
    program: Option<String>,
    instance: Option<String>,
    device: Option<String>,
}

/// An empty text is "not said"; any other text is one checked line.
fn part(text: &str) -> Result<Option<String>, ValueProblem> {
    if text.trim().is_empty() {
        Ok(None)
    } else {
        one_line(text, PART_MAX).map(Some)
    }
}

impl ChangeOrigin {
    /// An origin of `person` with program, instance and device (an empty text means "not said").
    ///
    /// # Errors
    /// `Character` or `TooLong` for a part that is there but is not one clean line.
    pub fn new(
        person: Option<Reference>,
        program: &str,
        instance: &str,
        device: &str,
    ) -> Result<Self, ValueProblem> {
        Ok(Self {
            person,
            program: part(program)?,
            instance: part(instance)?,
            device: part(device)?,
        })
    }

    /// The origin that tells nothing (for an exit that must not say where a change came from).
    #[must_use]
    pub fn untold() -> Self {
        Self {
            person: None,
            program: None,
            instance: None,
            device: None,
        }
    }

    /// The person of the connection, when it is said.
    #[must_use]
    pub fn person(&self) -> Option<&Reference> {
        self.person.as_ref()
    }

    /// The id of the program, when it is said.
    #[must_use]
    pub fn program(&self) -> Option<&str> {
        self.program.as_deref()
    }

    /// The instance of the program, when it is said.
    #[must_use]
    pub fn instance(&self) -> Option<&str> {
        self.instance.as_deref()
    }

    /// The device key, when it is said.
    #[must_use]
    pub fn device(&self) -> Option<&str> {
        self.device.as_deref()
    }

    /// Whether the origin tells nothing at all.
    #[must_use]
    pub fn is_untold(&self) -> bool {
        *self == Self::untold()
    }
}
