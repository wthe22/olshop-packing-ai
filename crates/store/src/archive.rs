//! Archive (archive.md): a date kept without its PDFs. Archiving deletes every PDF directly in the
//! date folder, the live batches' inputs last, so a date that stops half way is not archived and
//! can be archived again; or, with *Output PDFs only*, every PDF but the label PDFs. Nothing is
//! recorded: a date is archived when it has a live batch and none of their inputs is in its
//! folder, and its output PDFs are removed when none of its live batches' outputs is.

use std::fmt;
use std::fs;
use std::path::Path;

use jiff::civil::Date;

use crate::StoreError;
use crate::date::{DateFiles, DateFolder};
use crate::day::{DAY_TOML, Day, ORDER_CONTENTS_TOML, ORDERS_CSV};
use crate::files::files_in;
use crate::inputs::{is_input_name, live_inputs};
use crate::partial::partial_dir;

/// Whether a date folder holding `live_inputs` (its live batches' input file names) is archived.
pub fn is_archived(date_dir: &Path, live_inputs: &[String]) -> bool {
    !live_inputs.is_empty()
        && live_inputs
            .iter()
            .all(|name| !date_dir.join(name).is_file())
}

/// Whether a date not archived has had its output PDFs removed: it has a live batch and none of its
/// live batches' outputs is in its folder. Its outputs are written again from its files when asked.
pub fn outputs_removed(date_dir: &Path, day: &Day) -> bool {
    let outputs: Vec<String> = day
        .live
        .values()
        .flat_map(|live| live.output_files())
        .collect();
    !outputs.is_empty()
        && !is_archived(date_dir, &live_inputs(day))
        && outputs.iter().all(|name| !date_dir.join(name).is_file())
}

/// What lies directly in a date folder: its PDFs, inputs (stored label PDFs, live or not) and the
/// rest, its outputs, with their bytes; and the bytes of its data, the three files of its orders.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateSizes {
    pub inputs: usize,
    pub outputs: usize,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub data_bytes: u64,
}

/// How many input PDFs and output PDFs lie directly in `date_dir`, their sizes and the size of its
/// data files.
pub fn date_sizes(date_dir: &Path) -> Result<DateSizes, StoreError> {
    let mut counts = DateSizes::default();
    for name in files_in(date_dir)? {
        let data = [DAY_TOML, ORDERS_CSV, ORDER_CONTENTS_TOML].contains(&name.as_str());
        if !data && !name.to_lowercase().ends_with(".pdf") {
            continue;
        }
        let path = date_dir.join(&name);
        let bytes = fs::metadata(&path)
            .map_err(|e| StoreError::io(&path, e))?
            .len();
        if data {
            counts.data_bytes += bytes;
        } else if is_input_name(&name) {
            counts.inputs += 1;
            counts.input_bytes += bytes;
        } else {
            counts.outputs += 1;
            counts.output_bytes += bytes;
        }
    }
    Ok(counts)
}

/// What archiving deletes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchiveWhat {
    /// Every PDF of the date folder.
    #[default]
    All,
    /// Every PDF but the label PDFs: the group PDFs, summary PDFs, reprints and any other.
    Outputs,
}

/// Why a date is not archived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotArchivable {
    Today,
    /// `.partial/` holds an operation that is settled when the date opens.
    Partial,
    NoBatch,
    Archived,
    Damaged,
    /// *Output PDFs only*: it holds no PDF but its label PDFs.
    NoOutputs,
}

impl fmt::Display for NotArchivable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            NotArchivable::Today => "today is never archived",
            NotArchivable::Partial => {
                "an operation that did not finish waits in .partial; open the date first"
            }
            NotArchivable::NoBatch => "it has no saved batch",
            NotArchivable::Archived => "it is archived already",
            NotArchivable::Damaged => "its files are damaged",
            NotArchivable::NoOutputs => "it holds no output PDF",
        })
    }
}

/// A PDF directly in a date folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdfFile {
    pub name: String,
    pub bytes: u64,
}

/// What archiving a date deletes, in order: every other PDF, then the live batches' inputs.
#[derive(Debug)]
pub struct ArchivePlan {
    pub folder: DateFolder,
    pub pdfs: Vec<PdfFile>,
    live_inputs: Vec<String>,
}

impl ArchivePlan {
    pub fn bytes(&self) -> u64 {
        self.pdfs.iter().map(|pdf| pdf.bytes).sum()
    }
}

/// What archiving a date did.
#[derive(Debug, PartialEq, Eq)]
pub struct Archived {
    pub deleted: Vec<String>,
    /// The PDFs Windows refused to delete (most often open in a viewer); they stay.
    pub left: Vec<String>,
    /// None of its live inputs is left: the date is archived now.
    pub archived: bool,
}

/// The folder holds a PDF: without one, nothing of it can be archived. A cheap look before
/// [`plan_archive`] reads the date's files, as an archived date stays without its PDFs.
pub fn holds_pdf(dir: &Path) -> Result<bool, StoreError> {
    Ok(files_in(dir)?
        .iter()
        .any(|name| name.to_lowercase().ends_with(".pdf")))
}

/// What archiving `folder`'s date on `today` would delete (`what`: every PDF, or the output PDFs
/// only); a date that is not archived is refused with the reason.
pub fn plan_archive(
    folder: &DateFolder,
    today: Date,
    what: ArchiveWhat,
) -> Result<ArchivePlan, StoreError> {
    let refuse = |reason| Err(StoreError::NotArchivable(reason));
    if folder.date() == today {
        return refuse(NotArchivable::Today);
    }
    let dir = folder.dir();
    if partial_dir(dir).is_dir() {
        return refuse(NotArchivable::Partial);
    }
    let files = DateFiles::read(folder, false)?;
    if files.damage().is_some() {
        return refuse(NotArchivable::Damaged);
    }
    let live_inputs = live_inputs(files.day());
    if live_inputs.is_empty() {
        return refuse(NotArchivable::NoBatch);
    }
    if is_archived(dir, &live_inputs) {
        return refuse(NotArchivable::Archived);
    }
    let mut pdfs = Vec::new();
    for name in files_in(dir)? {
        if !name.to_lowercase().ends_with(".pdf") {
            continue;
        }
        if what == ArchiveWhat::Outputs && is_input_name(&name) {
            continue;
        }
        let path = dir.join(&name);
        let bytes = fs::metadata(&path)
            .map_err(|e| StoreError::io(&path, e))?
            .len();
        pdfs.push(PdfFile { name, bytes });
    }
    if what == ArchiveWhat::Outputs && pdfs.is_empty() {
        return refuse(NotArchivable::NoOutputs);
    }
    pdfs.sort_by_key(|pdf| live_inputs.contains(&pdf.name));
    Ok(ArchivePlan {
        folder: folder.clone(),
        pdfs,
        live_inputs,
    })
}

/// Delete the plan's PDFs in its order; the caller holds the data folder's lock. A PDF that cannot
/// be deleted is left and named, and the rest go on.
pub fn archive(plan: ArchivePlan) -> Archived {
    let dir = plan.folder.dir();
    let (mut deleted, mut left) = (Vec::new(), Vec::new());
    for pdf in plan.pdfs {
        match fs::remove_file(dir.join(&pdf.name)) {
            Ok(()) => deleted.push(pdf.name),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => left.push(pdf.name),
        }
    }
    Archived {
        archived: is_archived(dir, &plan.live_inputs),
        deleted,
        left,
    }
}
