//! `progress.txt` of a working folder: a line added at each step and never one rewritten,
//! `{time}\t{code}` and the code's fields, each after a tab. A line cut short by a stop is ended
//! before the next is added, and a line whose code is unknown, whose fields do not count right or
//! whose SHA-256 is not one is not read. Nothing is decided on it alone: it tells what was done,
//! proves `operation.toml` whole and gives each checked PDF's SHA-256.

use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use packing_engine::record::Datetime;

use crate::StoreError;

use super::PROGRESS_TXT;

/// A step of a change, as `progress.txt` writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    /// The change's kind.
    Started,
    /// `operation.toml` whole on disk: its SHA-256.
    OperationWritten,
    RecordsWritten,
    /// An undo's input PDFs copied into the owner's folder.
    CopiedOut,
    InputsCopied,
    /// A PDF made: its file.
    PdfMade,
    /// A made PDF whose check passed: its SHA-256 and file.
    PdfChecked,
    SavedAnyway,
    RecordsKept,
    SetAside,
    Switched,
    Resumed,
    Finished,
    /// A discard after the switch took out the files the change brought in; only then are the
    /// date's own put back.
    TakenOut,
}

const CODES: [(Code, &str, usize); 14] = [
    (Code::Started, "started", 1),
    (Code::OperationWritten, "operation_written", 1),
    (Code::RecordsWritten, "records_written", 0),
    (Code::CopiedOut, "copied_out", 0),
    (Code::InputsCopied, "inputs_copied", 0),
    (Code::PdfMade, "pdf_made", 1),
    (Code::PdfChecked, "pdf_checked", 2),
    (Code::SavedAnyway, "saved_anyway", 0),
    (Code::RecordsKept, "records_kept", 0),
    (Code::SetAside, "set_aside", 0),
    (Code::Switched, "switched", 0),
    (Code::Resumed, "resumed", 0),
    (Code::Finished, "finished", 0),
    (Code::TakenOut, "taken_out", 0),
];

impl Code {
    pub fn as_str(self) -> &'static str {
        CODES
            .iter()
            .find(|(code, _, _)| *code == self)
            .map_or("", |(_, word, _)| word)
    }

    fn fields(self) -> usize {
        CODES
            .iter()
            .find(|(code, _, _)| *code == self)
            .map_or(0, |(_, _, fields)| *fields)
    }

    fn parse(word: &str) -> Option<Code> {
        CODES
            .iter()
            .find(|(_, known, _)| *known == word)
            .map(|(code, _, _)| *code)
    }
}

/// One line of `progress.txt`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub time: String,
    pub code: Code,
    pub fields: Vec<String>,
}

pub(crate) fn append(dir: &Path, code: Code, fields: &[&str]) -> Result<(), StoreError> {
    debug_assert_eq!(fields.len(), code.fields(), "{code:?}");
    let path = dir.join(PROGRESS_TXT);
    let mut line = String::new();
    if !ends_whole(&path)? {
        line.push('\n');
    }
    line.push_str(&format!("{}\t{}", Datetime::now(), code.as_str()));
    for field in fields {
        line.push('\t');
        line.push_str(&field.replace(['\t', '\n', '\r'], " "));
    }
    line.push('\n');
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| StoreError::io(&path, e))?;
    file.write_all(line.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|e| StoreError::io(&path, e))
}

/// Whether `path` is missing, empty or ends with a line end.
fn ends_whole(path: &Path) -> Result<bool, StoreError> {
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(true),
        Err(error) => return Err(StoreError::io(path, error)),
    };
    let mut last = [0u8; 1];
    let read = file
        .seek(SeekFrom::End(-1))
        .and_then(|_| file.read_exact(&mut last));
    Ok(read.is_err() || last[0] == b'\n')
}

/// The lines of `progress.txt` that read; none when it is not there.
pub(crate) fn read(dir: &Path) -> Vec<Step> {
    let Ok(bytes) = fs::read(dir.join(PROGRESS_TXT)) else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&bytes);
    let whole = text.rfind('\n').map_or("", |end| &text[..end]);
    whole.lines().filter_map(step).collect()
}

fn step(line: &str) -> Option<Step> {
    let mut parts = line.split('\t');
    let time = parts.next()?;
    Datetime::parse(time).ok()?;
    let code = Code::parse(parts.next()?)?;
    let fields: Vec<String> = parts.map(str::to_string).collect();
    let hashed = matches!(code, Code::OperationWritten | Code::PdfChecked);
    if hashed && !fields.first().is_some_and(|field| is_sha256(field)) {
        return None;
    }
    (fields.len() == code.fields()).then(|| Step {
        time: time.to_string(),
        code,
        fields,
    })
}

fn is_sha256(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Whether `steps` say `operation.toml` was written whole with this SHA-256.
pub(crate) fn names_operation(steps: &[Step], seal: &str) -> bool {
    steps
        .iter()
        .any(|step| step.code == Code::OperationWritten && step.fields[0] == seal)
}

/// The SHA-256 the last `pdf_checked` line of `file` gives.
pub(crate) fn checked_hash<'a>(steps: &'a [Step], file: &str) -> Option<&'a str> {
    steps.iter().rev().find_map(|step| {
        (step.code == Code::PdfChecked && step.fields[1] == file).then(|| step.fields[0].as_str())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIME: &str = "2026-12-11T19:05:00+07:00";

    #[test]
    fn a_line_cut_short_or_run_into_the_next_is_not_read() {
        let dir = std::env::temp_dir().join(format!("packing-progress-cut-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let text = format!(
            "{TIME}\tstarted\tsave\n{TIME}\tpdf_checked\tab{TIME}\tswitched\n{TIME}\tnoted\n{TIME}\tswitched"
        );
        fs::write(dir.join(PROGRESS_TXT), text).unwrap();
        let steps = read(&dir);
        assert_eq!(steps.len(), 1);
        assert_eq!(
            (steps[0].code, steps[0].fields.as_slice()),
            (Code::Started, &["save".to_string()][..])
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_line_after_one_cut_short_starts_on_its_own() {
        let dir =
            std::env::temp_dir().join(format!("packing-progress-after-cut-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(PROGRESS_TXT), format!("{TIME}\tpdf_made\t1-A Sep")).unwrap();
        append(&dir, Code::Resumed, &[]).unwrap();
        let codes: Vec<Code> = read(&dir).iter().map(|step| step.code).collect();
        assert_eq!(codes, [Code::PdfMade, Code::Resumed]);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_written_line_reads_back_and_names_its_fields() {
        let dir =
            std::env::temp_dir().join(format!("packing-progress-back-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let [cc, aa, bb] = ['c', 'a', 'b'].map(|c| c.to_string().repeat(64));
        append(&dir, Code::OperationWritten, &[&cc]).unwrap();
        append(&dir, Code::PdfChecked, &[&aa, "1-A Sepatu x2.pdf"]).unwrap();
        append(&dir, Code::PdfChecked, &[&bb, "1-A Sepatu x2.pdf"]).unwrap();
        let steps = read(&dir);
        assert!(names_operation(&steps, &cc));
        assert!(!names_operation(&steps, &aa));
        assert_eq!(checked_hash(&steps, "1-A Sepatu x2.pdf"), Some(bb.as_str()));
        assert_eq!(checked_hash(&steps, "1-Z Lainnya x1.pdf"), None);
        for (code, word, _) in CODES {
            assert_eq!(Code::parse(word), Some(code));
        }
        fs::remove_dir_all(&dir).unwrap();
    }
}
