//! Cleanup (archive.md): a date kept without its PDFs. Only the PDFs the date's records name are
//! known: its inputs (stored input PDFs) and its outputs (the live batches' group PDFs); any other
//! file is not the app's and stays. *Delete All PDFs* deletes the known PDFs,
//! the live batches' inputs last, and none of them while another PDF could not be deleted, so a date
//! that is not done still holds them and can be cleaned up again; *Delete Output PDFs* deletes the known outputs. Nothing is recorded: a date's PDFs were
//! all deleted when it has a live batch and none of their inputs is in its folder.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::Path;

use jiff::civil::Date;

use crate::StoreError;
use crate::date::{DateFiles, DateFolder};
use crate::day::{DAY_TOML, Day, LiveBatch, RECORD_FILES};
use crate::files::files_in;
use crate::inputs::{is_input_name, is_known_input, live_inputs};
use crate::summary::order_count;
use crate::working::working_of;

/// Whether a date folder holding `live_inputs` (its live batches' input file names) is archived.
pub fn is_archived(date_dir: &Path, live_inputs: &[String]) -> bool {
    !live_inputs.is_empty()
        && live_inputs
            .iter()
            .all(|name| !date_dir.join(name).is_file())
}

/// What the Cleanup page shows of a date folder: its known input PDFs and output PDFs with their
/// bytes, and the bytes of its data, the three files of its orders. Every other file is other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateSizes {
    pub inputs: usize,
    pub outputs: usize,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub data_bytes: u64,
}

/// The known PDFs directly in `dir`, inputs and outputs, and the bytes of its data files.
fn known_pdfs(dir: &Path, day: &Day) -> Result<(Vec<PdfFile>, Vec<PdfFile>, u64), StoreError> {
    let outputs: BTreeSet<String> = day
        .live
        .values()
        .flat_map(LiveBatch::output_files)
        .collect();
    let (mut inputs, mut known, mut data_bytes) = (Vec::new(), Vec::new(), 0);
    for name in files_in(dir)? {
        let data = RECORD_FILES.contains(&name.as_str());
        let input = is_known_input(&name, day);
        if !data && !input && !outputs.contains(&name) {
            continue;
        }
        let path = dir.join(&name);
        let bytes = fs::metadata(&path)
            .map_err(|e| StoreError::io(&path, e))?
            .len();
        match (data, input) {
            (true, _) => data_bytes += bytes,
            (_, true) => inputs.push(PdfFile { name, bytes }),
            _ => known.push(PdfFile { name, bytes }),
        }
    }
    Ok((inputs, known, data_bytes))
}

/// What a cleanup deletes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchiveWhat {
    /// Every known PDF: the inputs and the outputs.
    #[default]
    All,
    /// The known outputs: the group PDFs.
    Outputs,
}

/// Why a date is not archived.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotArchivable {
    Today,
    /// A change of the date did not finish: it is resumed or discarded at start.
    Unfinished,
    NoBatch,
    Archived,
    Damaged,
    /// *Delete Output PDFs*: it holds no known output PDF.
    NoOutputs,
    /// *Delete Output PDFs*: an input PDF is missing, so its outputs cannot be made again.
    InputMissing,
}

impl fmt::Display for NotArchivable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            NotArchivable::Today => "today's PDFs are never deleted",
            NotArchivable::Unfinished => {
                "a change of it did not finish; open the app again to finish or cancel it"
            }
            NotArchivable::NoBatch => "it has no saved batch",
            NotArchivable::Archived => "its PDFs were deleted already",
            NotArchivable::Damaged => "its files are damaged",
            NotArchivable::NoOutputs => "it holds no output PDF",
            NotArchivable::InputMissing => {
                "one of its input PDFs is missing, so its output PDFs cannot be made again"
            }
        })
    }
}

/// A PDF directly in a date folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdfFile {
    pub name: String,
    pub bytes: u64,
}

/// What a cleanup of a date deletes, in order: its outputs, its other inputs, then the live
/// batches' inputs.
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

/// The folder holds a PDF a cleanup of `what` might delete: any PDF, or for the outputs one not named
/// as a stored input. Without one, nothing of it is cleaned up. A cheap look before [`plan_archive`]
/// reads the date's files, as a cleaned-up date stays without those PDFs.
pub fn holds_pdf(dir: &Path, what: ArchiveWhat) -> Result<bool, StoreError> {
    Ok(files_in(dir)?.iter().any(|name| {
        name.to_lowercase().ends_with(".pdf") && (what == ArchiveWhat::All || !is_input_name(name))
    }))
}

/// A date folder looked at once: its orders and the sizes the Cleanup page shows, and what each cleanup would
/// delete, or why it would not.
#[derive(Debug)]
pub struct DateLook {
    /// The orders saved on the date; none counted where its `day.toml` is damaged.
    pub orders: usize,
    pub sizes: DateSizes,
    pub all: Result<ArchivePlan, NotArchivable>,
    pub outputs: Result<ArchivePlan, NotArchivable>,
}

/// Look at `folder`'s date on `today`: its known PDFs, read from its records, and the two cleanups.
pub fn look_at_date(folder: &DateFolder, today: Date) -> Result<DateLook, StoreError> {
    let dir = folder.dir();
    let files = DateFiles::read(folder)?;
    let day = files.day();
    let (inputs, outputs, data_bytes) = known_pdfs(dir, day)?;
    let sizes = DateSizes {
        inputs: inputs.len(),
        outputs: outputs.len(),
        input_bytes: inputs.iter().map(|pdf| pdf.bytes).sum(),
        output_bytes: outputs.iter().map(|pdf| pdf.bytes).sum(),
        data_bytes,
    };
    let orders = match files.damage() {
        Some(damage) if damage.file == DAY_TOML => 0,
        _ => order_count(folder)?,
    };
    let live_inputs = live_inputs(day);
    let refusal = if folder.date() == today {
        Some(NotArchivable::Today)
    } else if !working_of(folder.data_dir(), folder.date())?.is_empty() {
        Some(NotArchivable::Unfinished)
    } else if files.damage().is_some() {
        Some(NotArchivable::Damaged)
    } else if live_inputs.is_empty() {
        Some(NotArchivable::NoBatch)
    } else if is_archived(dir, &live_inputs) {
        Some(NotArchivable::Archived)
    } else {
        None
    };
    if let Some(reason) = refusal {
        return Ok(DateLook {
            orders,
            sizes,
            all: Err(reason),
            outputs: Err(reason),
        });
    }
    let plan = |pdfs: Vec<PdfFile>| ArchivePlan {
        folder: folder.clone(),
        pdfs,
        live_inputs: live_inputs.clone(),
    };
    let input_missing = (live_inputs.iter()).any(|name| inputs.iter().all(|pdf| pdf.name != *name));
    let mut every: Vec<PdfFile> = outputs.iter().chain(&inputs).cloned().collect();
    every.sort_by_key(|pdf| live_inputs.contains(&pdf.name));
    Ok(DateLook {
        orders,
        sizes,
        all: Ok(plan(every)),
        outputs: match (outputs.is_empty(), input_missing) {
            (true, _) => Err(NotArchivable::NoOutputs),
            (false, true) => Err(NotArchivable::InputMissing),
            (false, false) => Ok(plan(outputs)),
        },
    })
}

/// What a cleanup of `folder`'s date on `today` would delete (`what`: every known PDF, or the known
/// outputs only); a date it cannot clean up is refused with the reason.
pub fn plan_archive(
    folder: &DateFolder,
    today: Date,
    what: ArchiveWhat,
) -> Result<ArchivePlan, StoreError> {
    let look = look_at_date(folder, today)?;
    match what {
        ArchiveWhat::All => look.all,
        ArchiveWhat::Outputs => look.outputs,
    }
    .map_err(StoreError::NotArchivable)
}

/// Delete the plan's PDFs in its order; the caller holds the data folder's lock. A PDF that cannot
/// be deleted is left and named, and the rest go on.
pub fn archive(plan: ArchivePlan) -> Archived {
    let dir = plan.folder.dir();
    let (mut deleted, mut left) = (Vec::new(), Vec::new());
    for pdf in plan.pdfs {
        if !left.is_empty() && plan.live_inputs.contains(&pdf.name) {
            continue;
        }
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
