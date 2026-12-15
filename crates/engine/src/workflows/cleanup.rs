//! Settings' *Delete output PDFs of dates older than* written into `config.toml`
//! (rules-file/config.md): the key `delete_output_pdfs_after_days` set or removed, everything else
//! in the file kept as it is, the owner's comments too.

use std::str::FromStr;

use toml_edit::{DocumentMut, value};

use super::{Workflows, WorkflowsError, load_workflows};

const KEY: &str = "delete_output_pdfs_after_days";

/// The config's text with `days` written, or the key removed with `None`, and the rules it now holds
/// with `parser`. A number the checks refuse (0) is not written.
pub fn write_delete_output_pdfs_after_days(
    parser: &str,
    text: &str,
    days: Option<u16>,
) -> Result<(String, Workflows), WorkflowsError> {
    load_workflows(parser, text)?;
    let mut doc = DocumentMut::from_str(text).expect("a file the rules loaded from is TOML");
    match days {
        Some(days) => doc[KEY] = value(i64::from(days)),
        None => {
            doc.remove(KEY);
        }
    }
    let written = doc.to_string();
    let workflows = load_workflows(parser, &written)?;
    Ok((written, workflows))
}
