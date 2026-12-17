//! What the New batch, Plan and save screens are sent, and the edits they send back. The
//! TypeScript interfaces in `app/src/lib/api/batch.ts` mirror these by hand.

use packing_batch::{ChosenFile, FileProblem, SaveProgress, SaveStage};
use packing_engine::ids::BatchId;
use packing_engine::label_order::SortKey;
use packing_engine::record::Sha256;
use serde::{Deserialize, Serialize};

use super::earlier::EarlierView;
use super::inputs::{InputView, ShopOrdersView};
use super::questions::QuestionsView;
use super::repeats::{RepeatView, SavedTodayView};
use super::report::ReportView;
use super::shops::ShopPromptView;

/// A label profile that is on, as the logo prompt's buttons name it: its courier's code and name
/// and its own name.
#[derive(Serialize)]
pub(super) struct ProfileOn {
    pub(super) courier: String,
    pub(super) courier_name: String,
    pub(super) name: String,
}

/// One chosen file as the file list shows it.
#[derive(Serialize)]
pub struct FileCheckView {
    pub(super) path: String,
    pub(super) name: String,
    /// The bytes' SHA-256: a file chosen again from another folder is the same file.
    pub(super) sha256: Sha256,
    pub(super) size: u64,
    /// `HH:MM` of the file's modify time.
    pub(super) time: String,
    /// None: the file does not open as a PDF.
    pub(super) pages: Option<u16>,
    /// Why it does not open; none when it does.
    pub(super) problem: Option<FileProblemView>,
    /// *used in batch n*: a live batch of the date read the same bytes.
    pub(super) used_in_batch: Option<BatchId>,
}

/// Why a chosen file does not open, as the list marks it.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileProblemView {
    NotPdf,
    Locked,
    Damaged,
}

/// `problem`: why the file does not open; none when it opens.
pub(super) fn file_view(file: &ChosenFile, problem: Option<FileProblem>) -> FileCheckView {
    FileCheckView {
        path: file.path.display().to_string(),
        name: file.filename.clone(),
        sha256: file.sha256.clone(),
        size: file.size,
        time: file.modify_time.zoned().strftime("%H:%M").to_string(),
        pages: problem.is_none().then_some(file.page_count),
        problem: problem.map(|problem| match problem {
            FileProblem::NotPdf => FileProblemView::NotPdf,
            FileProblem::Locked => FileProblemView::Locked,
            FileProblem::Damaged => FileProblemView::Damaged,
        }),
        used_in_batch: file.used_in,
    }
}

#[derive(Clone, Serialize)]
pub struct ReadProgress {
    pub(super) page: usize,
    pub(super) pages: usize,
}

/// The `save-progress` event: the stage and how far it has got.
#[derive(Clone, Serialize)]
pub struct SaveProgressEvent {
    stage: StageView,
    page: usize,
    pages: usize,
}

#[derive(Clone, Copy, Serialize)]
enum StageView {
    CopyingInputs,
    Writing,
    Verifying,
    Saving,
}

impl SaveProgressEvent {
    pub(crate) fn of(progress: SaveProgress) -> Self {
        let stage = match progress.stage {
            SaveStage::CopyingInputs => StageView::CopyingInputs,
            SaveStage::Writing => StageView::Writing,
            SaveStage::Verifying => StageView::Verifying,
            SaveStage::Saving => StageView::Saving,
        };
        Self {
            stage,
            page: progress.done,
            pages: progress.total,
        }
    }
}

/// What the New batch screen needs when reading ends, and again after every logo or shop answer.
#[derive(Serialize)]
pub struct ReadResult {
    pub(super) files: usize,
    /// The input PDFs read, in reading order, and the batch's orders by shop: what the Plan screen
    /// shows to check the files chosen.
    pub(super) inputs: Vec<InputView>,
    pub(super) shop_orders: Vec<ShopOrdersView>,
    pub(super) pages: usize,
    /// The orders of the batch, one copy each.
    pub(super) orders: usize,
    /// The orders read, those saved earlier included.
    pub(super) total_orders: usize,
    pub(super) already_saved: usize,
    /// What the read could not do, counted and per file.
    pub(super) report: ReportView,
    /// The Order IDs, tracking IDs and couriers to ask about, after the logos.
    pub(super) questions: QuestionsView,
    /// The batch an amend redoes: the Plan screen is titled *Redo batch `<b>`*.
    pub(super) amend: Option<BatchId>,
    /// The courier names the courier questions offer, in file order.
    pub(super) couriers: Vec<String>,
    /// The couriers' IDs, which a *New courier* cannot be given.
    pub(super) courier_codes: Vec<String>,
    /// The label profiles that are on, in file order, which the logo prompt's buttons show.
    pub(super) profiles: Vec<ProfileOn>,
    /// Whether a label profile is off: the questions offer to try those.
    pub(super) any_disabled: bool,
    /// The header images the rules do not know and the owner has not passed over.
    pub(super) logos: Vec<LogoView>,
    /// The shop prompt, asked after the logos.
    pub(super) shops: ShopPromptView,

    /// The orders that appear more than once, or that a batch of the date saved with another label,
    /// in reading order.
    pub(super) repeats: Vec<RepeatView>,
    /// The orders a batch of the date saved that the files print the same: left out.
    pub(super) saved_today: Vec<SavedTodayView>,
    /// What **Check** found on the dates before; none until it is pressed.
    pub(super) earlier: Option<Vec<EarlierView>>,
    pub(super) plan: PlanView,
}

/// What *Amend* opens with: the batch's own inputs as the file list and their read.
#[derive(Serialize)]
pub struct AmendStart {
    pub(super) batch: BatchId,
    pub(super) files: Vec<FileCheckView>,
    pub(super) read: ReadResult,
}

/// One unseen logo as the prompt shows it; `picture` is a PNG data URL, none when no page could
/// be read (the screen then shows the hash).
#[derive(Serialize)]
pub struct LogoView {
    pub(super) hash: String,
    pub(super) pages: usize,
    pub(super) orders: usize,
    pub(super) picture: Option<String>,
    /// The label page carrying it, drawn whole.
    pub(super) page: Option<String>,
    /// The token of that page most like its tracking ID, for a new courier's form.
    pub(super) tracking_id: Option<String>,
}

/// The Plan screen's data.
#[derive(Serialize)]
pub struct PlanView {
    pub(super) rows: Vec<PlanRow>,
    /// Two outputs of the batch share a name: *Save batch* waits.
    pub(super) has_duplicate_names: bool,
    /// Where **Add Group** inserts, above the rest row.
    pub(super) add_at: usize,
    /// The sort rule is one group that takes every order: one group PDF.
    pub(super) no_groups: bool,
    /// The label order of the groups without one of their own.
    pub(super) label_order: Vec<SortKey>,
    /// The name the plan is saved under: the sort rule's, or `Custom - Batch n` once changed for
    /// this batch, or an amended batch's own.
    pub(super) sort_rule: String,
    /// The rule of `config.toml` the plan was built from, for *Edit sort rule*; none for an amend
    /// whose rule is not there any more.
    pub(super) from_rule: Option<String>,
    /// The sort rules that are on, to choose from.
    pub(super) rules: Vec<String>,
}

/// One row of the Plan screen: a group of the plan, its last group taking the rest, or the
/// `? Uncategorised` group the plan's filters left orders for.
#[derive(Serialize)]
pub struct PlanRow {
    #[serde(flatten)]
    pub(super) kind: PlanRowKind,
    pub(super) code: String,
    pub(super) name: String,
    /// The filter as written; none on a group that takes every order left.
    pub(super) condition: Option<String>,
    pub(super) orders: usize,
    /// The order contents in printing order.
    pub(super) runs: Vec<RunView>,
    pub(super) pages: usize,
    /// The group PDF's name; empty when the group takes no order.
    pub(super) file_name: String,
    /// Its own label order; none: the batch's.
    pub(super) label_order: Option<Vec<SortKey>>,
    pub(super) skipped: bool,
    /// The code of the earlier row whose file has the same name.
    pub(super) duplicate_of: Option<String>,
    pub(super) can_move_up: bool,
    pub(super) can_move_down: bool,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlanRowKind {
    /// A group of the plan, edited through its index.
    Entry { index: usize },
    /// The plan's last group, with no filter: it takes every order left and never moves.
    Rest { index: usize },
    /// `? Uncategorised`: not a group of the plan, so it has no edits.
    Generated,
}

/// One order content of a group: its items and how many orders have it.
#[derive(Serialize)]
pub struct RunView {
    pub(super) contents: String,
    pub(super) orders: usize,
}

/// One plan change from the window, applied in order.
#[derive(Deserialize, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlanEdit {
    SetSkipped {
        index: usize,
        skipped: bool,
    },
    MoveUp {
        index: usize,
    },
    MoveDown {
        index: usize,
    },
    /// A one-off group at `at`, above the rest row.
    Add {
        at: usize,
        code: String,
        name: String,
        condition: String,
    },
    /// The group PDF's whole name.
    Rename {
        index: usize,
        name: String,
    },
    /// The label order of the groups without one of their own.
    SetBatchOrder {
        order: Vec<SortKey>,
    },
    /// A group's own label order; none: the batch's.
    SetGroupOrder {
        index: usize,
        order: Option<Vec<SortKey>>,
    },
}

/// What *Save batch* did: saved, or stopped by the verifier's findings.
#[derive(Serialize)]
pub struct SaveResultView {
    pub(super) batch: BatchId,
    pub(super) pdfs: usize,
    pub(super) saved: bool,
    pub(super) errors: Vec<String>,
    pub(super) warnings: Vec<String>,
    /// What failed after the commit: the batch is saved, and the next start asks to finish it.
    pub(super) after_save: Vec<String>,
}
