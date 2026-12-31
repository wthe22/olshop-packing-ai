//! The packing app window back end: the app state and setup. The window commands live in
//! [`commands`]; the batch steps they call are `packing-batch`'s.
//!
//! The data folder is the one `packing-app.toml` beside the program names. Other copies of the
//! app, on this PC or another, may use the same folder: every write holds its lock, and every read
//! checks the date's `day.toml` on disk first. The open date and the open draft are app state; a
//! date's three files are its truth.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use jiff::civil::Date;
use packing_batch::Draft;

use packing_engine::sorting::PlanGroup;
use packing_pdf::worker::PdfWorker;
use packing_store::{
    DataLock, DateFiles, DateFolder, Day, InputProblem, MissingOutput, StoreError, open_date,
};
use tauri::Manager;

pub mod commands;
mod settings;
mod stops;
mod summaries;
#[cfg(test)]
mod testing;

use commands::range::ShownRange;
use commands::search::Walk;
pub(crate) use stops::Stops;
pub(crate) use summaries::DateSummaries;

/// The app's version, as Settings › About and the PDFs show it.
pub(crate) const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// What a write in read-only mode says.
pub(crate) const READ_ONLY: &str = "Read-only: the data can be viewed but not changed.";

/// What a write to a date the owner made read only says.
pub(crate) const DATE_READ_ONLY: &str = "A file of this date was changed outside the app, so the \
    date is read only until the app starts again.";

/// What a change that needs a date's PDFs says on an archived date.
pub(crate) const ARCHIVED: &str =
    "All PDFs of this date were deleted, so the date can no longer be printed or changed.";

/// The data folder in use and its open date.
pub(crate) struct Data {
    pub dir: PathBuf,
    /// Opened read-only: nothing in the data folder is written, not even its lock.
    pub read_only: bool,
    pub day: Option<OpenDay>,
    /// The data folder's dates as the last look for other copies' changes found them.
    pub dates: Vec<Date>,
    /// The dates the owner made read only, a file of each changed outside the program or missing;
    /// kept until the program closes.
    pub read_only_dates: HashSet<Date>,
}

impl Data {
    /// A folder that cannot be written stops here, at its lock file; another copy of the app may
    /// be writing to it meanwhile.
    pub(crate) fn new(dir: PathBuf) -> Result<Self, StoreError> {
        DataLock::try_acquire(&dir)?;
        Ok(Self {
            dir,
            read_only: false,
            day: None,
            dates: Vec::new(),
            read_only_dates: HashSet::new(),
        })
    }

    /// The data folder for reading only: no lock is taken and no unfinished change is asked about.
    pub(crate) fn read_only(dir: PathBuf) -> Self {
        Self {
            dir,
            read_only: true,
            day: None,
            dates: Vec::new(),
            read_only_dates: HashSet::new(),
        }
    }

    /// The `date` to read: read and checked again unless it is the one open and no
    /// other copy of the app has written to it since. While another copy writes, it opens for
    /// viewing only and the next read opens it again; read-only, it always opens for viewing.
    pub(crate) fn open_day(&mut self, date: Date) -> Result<&mut OpenDay, String> {
        if !self.is_open(date) {
            let lock = match self.read_only || self.is_read_only(date) {
                true => None,
                false => DataLock::try_acquire(&self.dir).map_err(|error| error.to_string())?,
            };
            self.open(date, lock.as_ref())?;
        }
        Ok(self.day.as_mut().expect("opened above"))
    }

    /// The `date` for a write under `lock`: opened again when another copy wrote to it since, so the
    /// write decides on the files as they are on disk.
    pub(crate) fn day_to_write(
        &mut self,
        date: Date,
        lock: &DataLock,
    ) -> Result<&mut OpenDay, String> {
        if self.is_read_only(date) {
            return Err(DATE_READ_ONLY.to_string());
        }
        if !self.is_open(date) {
            self.open(date, Some(lock))?;
        }
        Ok(self.day.as_mut().expect("opened above"))
    }

    /// The owner made `date` read only: a file of it was changed outside the program.
    pub(crate) fn is_read_only(&self, date: Date) -> bool {
        self.read_only_dates.contains(&date)
    }

    fn is_open(&self, date: Date) -> bool {
        self.day.as_ref().is_some_and(|day| {
            day.folder.date() == date
                && (day.settled || self.read_only || self.is_read_only(date))
                && !day.files.changed_on_disk()
        })
    }

    /// Read and check `date`; checked alone when this copy holds the lock.
    fn open(&mut self, date: Date, lock: Option<&DataLock>) -> Result<(), String> {
        let folder = DateFolder::new(&self.dir, date);
        let opened = open_date(&folder).map_err(|error| error.to_string())?;
        self.day = Some(OpenDay {
            folder,
            files: opened.files,
            archived: opened.archived,
            inputs: opened.inputs,
            outputs: opened.outputs,
            settled: lock.is_some(),
        });
        Ok(())
    }
}

/// A date of the data folder as its files hold it, and what its open-time checks found.
pub(crate) struct OpenDay {
    pub folder: DateFolder,
    pub files: DateFiles,
    /// Its PDFs were removed: nothing that needs one is offered or done.
    pub archived: bool,
    pub inputs: Vec<InputProblem>,
    pub outputs: Vec<MissingOutput>,
    /// Opened while no other copy of the app wrote: the outputs checked after that copy's moves.
    pub settled: bool,
}

impl OpenDay {
    /// Refuse a change that needs the date's PDFs when they were removed.
    pub(crate) fn not_archived(&self) -> Result<(), String> {
        match self.archived {
            true => Err(ARCHIVED.to_string()),
            false => Ok(()),
        }
    }

    /// The date as it now is, for work that goes on without holding the data folder's state.
    pub(crate) fn copied(&self) -> (DateFolder, Day) {
        (self.folder.clone(), self.files.day().clone())
    }
}

/// One group of the open draft's plan as the owner left it.
#[derive(Clone, Debug)]
pub(crate) struct PlanEntry {
    pub group: PlanGroup,
    /// Skipped for this batch only.
    pub skipped: bool,
}

/// What the logo prompt shows of an unseen logo or tag, as PNG data URLs: the logo as printed
/// (none for a tag, or when no page could be read, and the prompt shows the hash), and the label
/// page it is on.
#[derive(Clone, Debug, Default)]
pub(crate) struct Pictures {
    pub logo: Option<String>,
    pub page: Option<String>,
}

/// A batch read but not saved, on the date it was read for.
#[derive(Clone)]
pub(crate) struct OpenDraft {
    pub date: Date,
    pub draft: Draft,
    pub entries: Vec<PlanEntry>,
    /// Each unseen logo's hash, and each unseen tag, with what the prompt shows of it.
    pub pictures: HashMap<String, Pictures>,
    /// Unseen logos passed over for this batch (their orders given a courier by a disabled
    /// profile): no more a problem.
    pub skipped_logos: Vec<String>,
    /// A tick, a move, an added group or a label order changed the plan for this batch: it is saved as
    /// `Custom - Batch n`, and `draft.rule_name` stays the rule it came from.
    pub custom: bool,
    /// What **Check** found of the batch's orders on the dates before; none until it is pressed.
    pub earlier: Option<Vec<commands::batch::earlier::SavedBefore>>,
}

impl OpenDraft {
    /// Sort the draft by the groups not skipped, in the owner's order.
    pub(crate) fn apply_plan(&mut self) {
        self.draft.plan.groups = self
            .entries
            .iter()
            .filter(|entry| !entry.skipped)
            .map(|entry| entry.group.clone())
            .collect();
    }
}

/// What the window back end keeps between commands. None of it is stored.
pub struct AppState {
    program: PathBuf,
    data: Mutex<Option<Data>>,
    worker: Mutex<Option<PdfWorker>>,
    draft: Mutex<Option<OpenDraft>>,
    /// The stop flags of the read of a batch's labels and of Check data's read of a date.
    read_stop: Stops,
    check_stop: Stops,
    /// The search shown, while Search is open.
    search: Mutex<Option<Arc<Mutex<Walk>>>>,
    /// The summary of several dates shown, while the Summary page is open.
    range: Mutex<Option<ShownRange>>,
    /// The stop flags of the running search and of the dates of a summary being read.
    search_stop: Stops,
    range_stop: Stops,
    summaries: DateSummaries,
}

impl AppState {
    pub(crate) fn new(program: PathBuf) -> Self {
        Self {
            program,
            data: Mutex::new(None),
            worker: Mutex::new(None),
            draft: Mutex::new(None),
            read_stop: Stops::default(),
            check_stop: Stops::default(),
            search: Mutex::default(),
            range: Mutex::default(),
            search_stop: Stops::default(),
            range_stop: Stops::default(),
            summaries: DateSummaries::default(),
        }
    }

    /// The folder the program runs from: `packing-app.toml` is here.
    pub(crate) fn program(&self) -> &Path {
        &self.program
    }

    pub(crate) fn has_data(&self) -> bool {
        self.data.lock().unwrap().is_some()
    }

    /// Use `data` from now on.
    pub(crate) fn set_data(&self, data: Data) {
        *self.data.lock().unwrap() = Some(data);
    }

    /// Use no data folder until the next is opened.
    pub(crate) fn clear_data(&self) {
        *self.data.lock().unwrap() = None;
    }

    /// Run `f` with the data folder, or say that none is set.
    pub(crate) fn with_data<R>(
        &self,
        f: impl FnOnce(&mut Data) -> Result<R, String>,
    ) -> Result<R, String> {
        let mut guard = self.data.lock().unwrap();
        let data = guard
            .as_mut()
            .ok_or_else(|| "No data folder is set yet.".to_string())?;
        f(data)
    }

    /// Run `f` with the data folder unless another command is using it now, or none is set:
    /// `None` then.
    pub(crate) fn try_with_data<R>(
        &self,
        f: impl FnOnce(&mut Data) -> Result<R, String>,
    ) -> Result<Option<R>, String> {
        let Ok(mut guard) = self.data.try_lock() else {
            return Ok(None);
        };
        guard.as_mut().map(f).transpose()
    }

    /// Run `write` holding the data folder's lock. The lock is taken before the data folder's
    /// state, so while another copy of the app writes, this one waits without holding up the
    /// window's other commands. Read-only, nothing is run.
    pub(crate) fn write_data<R>(
        &self,
        write: impl FnOnce(&mut Data, &DataLock) -> Result<R, String>,
    ) -> Result<R, String> {
        let dir = self.with_data(|data| match data.read_only {
            true => Err(READ_ONLY.to_string()),
            false => Ok(data.dir.clone()),
        })?;
        let lock = DataLock::acquire(&dir).map_err(|error| error.to_string())?;
        self.with_data(|data| write(data, &lock))
    }

    /// Run `write` on `date` holding the data folder's lock.
    pub(crate) fn write_day<R>(
        &self,
        date: Date,
        write: impl FnOnce(&mut OpenDay) -> Result<R, String>,
    ) -> Result<R, String> {
        self.write_data(|data, lock| write(data.day_to_write(date, lock)?))
    }

    /// Spawn the PDFium worker on first use, binding `pdfium.dll` from [`pdfium_dir`]. Returns
    /// whether a worker is available.
    pub(crate) fn ensure_worker(&self) -> bool {
        let mut guard = self.worker.lock().unwrap();
        if guard.is_some() {
            return true;
        }
        match PdfWorker::spawn(pdfium_dir()) {
            Ok(worker) => {
                *guard = Some(worker);
                true
            }
            Err(_) => false,
        }
    }

    /// Run `f` with the PDFium worker when there is one.
    pub(crate) fn with_any_worker<R>(&self, f: impl FnOnce(Option<&PdfWorker>) -> R) -> R {
        f(self.worker.lock().unwrap().as_ref())
    }

    /// Run `f` with the PDFium worker while holding its lock, or say that there is none. A long run
    /// holds neither the draft nor the data folder meanwhile, so the window's other commands go on.
    pub(crate) fn with_worker<R>(&self, f: impl FnOnce(&PdfWorker) -> R) -> Result<R, String> {
        let guard = self.worker.lock().unwrap();
        let worker = guard.as_ref().ok_or_else(|| {
            "PDFs cannot be read: pdfium.dll could not be loaded. Unpack the app again, with \
             pdfium.dll in the same folder."
                .to_string()
        })?;
        Ok(f(worker))
    }

    /// Keep a freshly read draft, replacing any earlier one, unless its read was stopped by `stop`:
    /// whether it was kept.
    pub(crate) fn set_draft(&self, open: OpenDraft, stop: &AtomicBool) -> bool {
        let mut draft = self.draft.lock().unwrap();
        let keep = !stop.load(Ordering::Relaxed);
        if keep {
            *draft = Some(open);
        }
        keep
    }

    /// Run `f` with the open draft, or say that no batch is being prepared.
    pub(crate) fn with_draft<R>(
        &self,
        f: impl FnOnce(&mut OpenDraft) -> Result<R, String>,
    ) -> Result<R, String> {
        let mut guard = self.draft.lock().unwrap();
        let open = guard
            .as_mut()
            .ok_or_else(|| "No batch is being prepared.".to_string())?;
        f(open)
    }

    /// Let the batch being prepared go: the open draft, and a read that would open one.
    pub(crate) fn clear_draft(&self) {
        self.read_stop.stop();
        *self.draft.lock().unwrap() = None;
    }

    /// The stop flag of the read of a batch's labels.
    pub(crate) fn read_stop(&self) -> &Stops {
        &self.read_stop
    }

    /// The stop flag of Check data's read of a date.
    pub(crate) fn check_stop(&self) -> &Stops {
        &self.check_stop
    }

    /// Each date's summary.
    pub(crate) fn summaries(&self) -> &DateSummaries {
        &self.summaries
    }

    /// The search shown, while Search is open.
    pub(crate) fn search(&self) -> &Mutex<Option<Arc<Mutex<Walk>>>> {
        &self.search
    }

    /// The stop flag of the running search or its export.
    pub(crate) fn search_stop(&self) -> &Stops {
        &self.search_stop
    }

    /// The summary of several dates shown, while the Summary page is open.
    pub(crate) fn range(&self) -> &Mutex<Option<ShownRange>> {
        &self.range
    }

    /// The stop flag of the dates of a summary being read.
    pub(crate) fn range_stop(&self) -> &Stops {
        &self.range_stop
    }
}

/// The folder the program runs from.
pub(crate) fn program_folder() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

/// The folder with `pdfium.dll`: the program's own folder, else (in development builds)
/// `vendor`, so both `npm run tauri dev` and the portable build work.
pub(crate) fn pdfium_dir() -> PathBuf {
    let exe_dir = program_folder();
    if exe_dir.join("pdfium.dll").is_file() {
        return exe_dir;
    }
    #[cfg(debug_assertions)]
    {
        let vendor = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor");
        if vendor.join("pdfium.dll").is_file() {
            return vendor;
        }
    }
    exe_dir
}

/// Today's date on the PC; the Day screen opens there.
pub(crate) fn today() -> Date {
    jiff::Zoned::now().date()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::new(program_folder()))
        .setup(|app| {
            // The OS window title carries the version from the one place
            // ([`commands::start::window_title`]). It is set here, on the Rust side: setting it
            // from the window would need the `core:window:allow-set-title` permission, which no
            // screen needs. The window `title` in `tauri.conf.json` is the bare name.
            if let Some(window) = app.get_webview_window("main") {
                window.set_title(&commands::start::window_title())?;
                // The title bar takes the stored theme before the window draws; a settings file
                // that does not read is reported by `start_info`.
                let theme = settings::theme(&program_folder()).unwrap_or_default();
                window.set_theme(commands::start::window_theme(theme))?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::start::start_info,
            commands::start::use_program_folder,
            commands::start::choose_data_folder,
            commands::start::about,
            commands::start::unknown_keys,
            commands::start::set_theme,
            commands::start::show_in_folder,
            commands::read_only::read_only,
            commands::read_only::leave_read_only,
            commands::migrate::migrate_data,
            commands::unfinished::unfinished_changes,
            commands::unfinished::resume_unfinished,
            commands::unfinished::discard_unfinished,
            commands::day::day_overview,
            commands::day::edited::files_read_only,
            commands::day::check::check_date,
            commands::batch::view_interrupted,
            commands::day::check::fix_date,
            commands::day::set_printed,
            commands::day::set_sent,
            commands::day::revert_last,
            commands::day::open_output,
            commands::day::print_output,
            commands::day::output_pdf,
            commands::day::reprint::reprint_orders,
            commands::day::reprint::reprint_page,
            commands::day::reprint::reprint_pdf,
            commands::day::summary::summary_view,
            commands::day::summary::save_summary_pdf,
            commands::panel::panel_dates,
            commands::archive::archive_preview,
            commands::archive::archive_scope,
            commands::archive::archive_page,
            commands::archive::delete_output_pdfs_after_days,
            commands::archive::set_delete_output_pdfs_after_days,
            commands::item_names::item_name_separators,
            commands::item_names::set_item_name_separators,
            commands::accounts::accounts_list,
            commands::accounts::accounts_save,
            commands::changes::data_changes,
            commands::search::search_orders,
            commands::search::search_more,
            commands::search::search_cancel,
            commands::search::search_close,
            commands::search::search_export,
            commands::range::range_summary_view,
            commands::range::range_summary_cancel,
            commands::range::range_summary_close,
            commands::range::save_range_summary_pdf,
            commands::reminders::reminders_list,
            commands::reminders::reminder_add,
            commands::reminders::reminder_set_notes,
            commands::reminders::reminder_delete,
            commands::reminders::reminders_look,
            commands::batch::check_files,
            commands::batch::sort_rules,
            commands::batch::read_labels,
            commands::batch::choose_rule,
            commands::batch::cancel_read,
            commands::batch::answer_logo,
            commands::batch::answer_check_logo,
            commands::day::check::cancel_check,
            commands::day::check::migrate_day,
            commands::batch::answer_shop,
            commands::batch::give_order_id,
            commands::batch::add_order_id_form,
            commands::batch::give_tracking_id,
            commands::batch::give_courier,
            commands::batch::read_draft_again,
            commands::batch::take_off_file,
            commands::batch::input_pdf,
            commands::batch::open_input,
            commands::batch::try_disabled,
            commands::batch::use_disabled,
            commands::batch::enable_disabled,
            commands::batch::question_page,
            commands::couriers::courier_form,
            commands::couriers::courier_rename,
            commands::couriers::courier_delete,
            commands::profiles::profile_add,
            commands::profiles::profile_change,
            commands::profiles::profile_delete,
            commands::profiles::logo_move,
            commands::parse_rules::parse_rules,
            commands::parse_rules::parse_list_write,
            commands::couriers::courier_add,
            commands::rules::rules_list,
            commands::rules::rules_load,
            commands::rules::rules_check,
            commands::rules::rules_save,
            commands::rules::rule_new,
            commands::rules::rule_rename,
            commands::rules::rule_enable,
            commands::rules::rule_delete,
            commands::rules::rules_check_text,
            commands::rules::rules_save_text,
            commands::rules::filter_to_tree,
            commands::rules::tree_to_filter,
            commands::batch::pick_copy,
            commands::batch::earlier::check_earlier,
            commands::batch::earlier::check_day_before,
            commands::batch::plan,
            commands::batch::save_batch,
            commands::batch::discard_draft,
            commands::batch::start_amend,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
