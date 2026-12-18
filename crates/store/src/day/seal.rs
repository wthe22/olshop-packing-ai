//! A file's seal: its last line, `# sha256: <hex>`, the SHA-256 of the text before it. `day.toml`
//! and `operation.toml` carry one.

use packing_engine::record::Sha256;

use crate::files::sha256_of_bytes;

const SEAL: &str = "# sha256: ";

/// The text with its last line: the SHA-256 of the text before it.
pub(crate) fn sealed(text: String, sha256: &Sha256) -> String {
    format!("{text}{SEAL}{sha256}\n")
}

/// The text before the last line, and the SHA-256 that line names; none when the last line is
/// not a seal.
pub fn unseal(text: &str) -> Option<(&str, &str)> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let at = body.rfind('\n').map_or(0, |at| at + 1);
    let hex = body[at..].strip_prefix(SEAL)?.trim_end_matches('\r');
    Some((&text[..at], hex))
}

/// The text before the seal; all of it when its last line is no seal (a `day.toml` written by hand).
pub(crate) fn body_of(text: &str) -> &str {
    unseal(text).map_or(text, |(body, _)| body)
}

/// Whether the last line is a seal and names the SHA-256 of the text before it. One that does not
/// hold is only warned about: the file was changed outside the program, and is read as it is.
pub(crate) fn seal_holds(text: &str) -> bool {
    unseal(text).is_some_and(|(body, seal)| sha256_of_bytes(body.as_bytes()).as_str() == seal)
}
