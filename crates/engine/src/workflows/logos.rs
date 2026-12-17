//! The logos the owner lists by their hash on the Parse rules page (parse-rules.md): a label
//! profile's, and the images that are not couriers. The hash is how the program knows a header
//! image, so a logo copied from one list into another moves with it.

use std::fmt;

use toml_edit::Value;

use super::inline::{described, inline_of, put, spaced, text_of};

/// A logo as the owner leaves it: the hash of its image, and the owner's words about it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogoEdit {
    pub hash: String,
    pub description: String,
}

/// Why a list of logos was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogoFault {
    /// A description with no hash, by its description.
    NoHash(String),
    /// A hash that is not one, as typed.
    NotHash(String),
    /// A hash the list gives twice.
    Twice(String),
}

impl fmt::Display for LogoFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogoFault::NoHash(description) => write!(f, "Type the hash of the logo {description}."),
            LogoFault::NotHash(hash) => {
                write!(f, "{hash} is not a hash: 16 characters, 0 to 9 and a to f.")
            }
            LogoFault::Twice(hash) => write!(f, "The logo {hash} is listed twice."),
        }
    }
}

/// Whether `text` is a hash as the file writes one: 16 lower-case hex digits.
pub(super) fn is_hash(text: &str) -> bool {
    text.len() == 16
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The logos trimmed, each hash in lower case and a row left empty left out; refused while a hash
/// is not one or is given twice.
pub(super) fn checked_logos(logos: &[LogoEdit]) -> Result<Vec<LogoEdit>, LogoFault> {
    let mut checked: Vec<LogoEdit> = Vec::new();
    for logo in logos {
        let (typed, description) = (logo.hash.trim(), logo.description.trim());
        if typed.is_empty() {
            match description.is_empty() {
                true => continue,
                false => return Err(LogoFault::NoHash(description.to_string())),
            }
        }
        let hash = typed.to_ascii_lowercase();
        if !is_hash(&hash) {
            return Err(LogoFault::NotHash(typed.to_string()));
        }
        if checked.iter().any(|seen| seen.hash == hash) {
            return Err(LogoFault::Twice(hash));
        }
        checked.push(LogoEdit {
            hash,
            description: description.to_string(),
        });
    }
    Ok(checked)
}

/// The logos as entries of a `logos` list, in their order: one the list held, by its hash, is
/// written into its old entry, so the keys a newer copy wrote stay.
pub(super) fn logo_values(old: &[Value], logos: &[LogoEdit]) -> Vec<Value> {
    (logos.iter())
        .map(|logo| {
            let was = old
                .iter()
                .find(|was| text_of(was, "hash") == Some(&logo.hash));
            let mut entry = inline_of(was);
            put(&mut entry, "hash", Some(Value::from(logo.hash.as_str())));
            put(&mut entry, "description", described(&logo.description));
            spaced(entry)
        })
        .collect()
}
