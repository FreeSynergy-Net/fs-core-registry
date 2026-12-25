//! `Reference`: the absolute IRI that is the id of an object.
//!
//! Pattern: Value Object (Adapter over the free crate `iri-string`) - a reference is an identity (AS2 `id`), so it gets
//! only the case and percent-code normalisation of RFC 3986 6.2.2.1 and 6.2.2.2 (never the path, never dot segments):
//! two spellings of one id compare equal.

use std::fmt::Write as _;

use iri_string::types::{IriReferenceStr, IriStr};

use crate::ValueProblem;

/// Longest URI we accept, in bytes (the usual practical limit of servers).
pub const URI_MAX: usize = 2048;

/// Checks that `typed` is an absolute IRI and returns it trimmed.
fn absolute(typed: &str) -> Result<&str, ValueProblem> {
    let t = typed.trim();
    if t.is_empty() {
        return Err(ValueProblem::Empty);
    }
    if t.len() > URI_MAX {
        return Err(ValueProblem::TooLong);
    }
    if IriStr::new(t).is_ok() {
        return Ok(t);
    }
    // Tell "no scheme" from "broken": a relative reference is well formed but not absolute.
    if IriReferenceStr::new(t).is_ok() {
        Err(ValueProblem::NotAbsolute)
    } else {
        Err(ValueProblem::BadUri)
    }
}

/// The syntax-based normal form of a reference (RFC 3986 6.2.2.1 case, 6.2.2.2 percent codes): scheme and host in
/// lower case; for `urn:` the namespace id in lower case, and for `urn:uuid:` the UUID in lower case; percent codes
/// with upper-case hex, and the codes of unreserved ASCII (`A-Za-z0-9-._~`) decoded. The path, query, fragment and
/// user info keep their case; dot segments stay (no scheme-based normalisation).
fn reference_form(t: &str) -> String {
    let (scheme, rest) = t.split_once(':').unwrap_or((t, ""));
    let scheme = scheme.to_ascii_lowercase();
    let rest = percent_normal(rest);
    let rest = if scheme == "urn" {
        let (nid, nss) = rest.split_once(':').unwrap_or((rest.as_str(), ""));
        let nid = nid.to_ascii_lowercase();
        if nid == "uuid" {
            format!("{nid}:{}", nss.to_ascii_lowercase())
        } else if nss.is_empty() && !rest.contains(':') {
            nid
        } else {
            format!("{nid}:{nss}")
        }
    } else if let Some(after) = rest.strip_prefix("//") {
        let end = after.find(['/', '?', '#']).unwrap_or(after.len());
        let (authority, tail) = after.split_at(end);
        let (user, host) = authority
            .rsplit_once('@')
            .map_or(("", authority), |(u, h)| (u, h));
        let at = if authority.contains('@') { "@" } else { "" };
        format!("//{user}{at}{}{tail}", host.to_ascii_lowercase())
    } else {
        rest
    };
    format!("{scheme}:{rest}")
}

/// Percent codes with upper-case hex; a code of an unreserved ASCII character is replaced by the character.
fn percent_normal(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < b.len() {
        let code = (b[i] == b'%' && i + 2 < b.len())
            .then(|| {
                let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok()?;
                u8::from_str_radix(hex, 16).ok()
            })
            .flatten();
        if let Some(v) = code {
            if v.is_ascii_alphanumeric() || matches!(v, b'-' | b'.' | b'_' | b'~') {
                out.push(char::from(v));
            } else {
                let _ = write!(out, "%{v:02X}");
            }
            i += 3;
        } else {
            let ch = text[i..].chars().next().unwrap_or('%');
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

/// A reference to an object: the absolute IRI that is its AS2 `id`, in the normal form of `reference_form`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Reference(String);

impl Reference {
    /// Reads an absolute IRI with something after the scheme (`x:` names nothing); spaces around it are ignored.
    ///
    /// # Errors
    /// `Empty`, `TooLong` (over [`URI_MAX`]), `NotAbsolute` (no scheme), `BadUri`.
    pub fn parse(typed: &str) -> Result<Self, ValueProblem> {
        let t = absolute(typed)?;
        if t.split_once(':').is_none_or(|(_, rest)| rest.is_empty()) {
            return Err(ValueProblem::BadUri);
        }
        Ok(Self(reference_form(t)))
    }

    /// The reference in its normal form.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The normal form as owned text: what a canonical encoder writes (two spellings of one id give the same text).
    #[must_use]
    pub fn canonical(&self) -> String {
        self.0.clone()
    }
}

impl std::fmt::Display for Reference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl crate::BasicValue for Reference {
    const KIND: crate::BasicType = crate::BasicType::Reference;

    fn parse(typed: &str) -> Result<Self, ValueProblem> {
        Self::parse(typed)
    }

    fn canonical(&self) -> String {
        self.0.clone()
    }
}
