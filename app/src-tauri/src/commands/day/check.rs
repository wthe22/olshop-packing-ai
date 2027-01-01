//! The Check data page: a date's labels read again from its stored input PDFs, each order that
//! differs from what they give now, with its progress, the courier logos the rules do not know,
//! with the label page each is on, and the pages that read otherwise than they were saved. **Fix**
//! writes the values found; a date of an older format is migrated, its inputs read.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Sender};
use std::thread;

use packing_batch::{
    BatchError, CheckRequest, CheckStep, Difference, Field, FixOutcome, PageNow, PageRead, Problem,
    ProblemKind, Reads, Unseen, check_date as check_labels, commit_fix, migrate_date,
    value_problems,
};
use packing_engine::record::PageReason;
use packing_engine::workflows::{Workflows, courier_name};
use packing_pdf::PdfError;
use packing_pdf::worker::PdfWorker;
use packing_store::{DateFiles, DateFolder, InputState, open_date, stale_schema};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use super::date_of;
use crate::commands::batch::logo;
use crate::commands::day::after_save;
use crate::commands::in_background;
use crate::{AppState, READ_ONLY, settings};

/// What checking a date found (Check data page).
#[derive(Debug, Serialize)]
pub struct DateCheck {
    #[serde(flatten)]
    found: Found,
    /// The saved values that open but do not make sense; none for a date changed outside the
    /// program.
    problems: Vec<ProblemView>,
    /// The older schema its `day.toml` names (`3.2`), which **Fix** migrates, its inputs read; none
    /// when it is the latest. Its labels are not read before.
    old_format: Option<String>,
}

/// One saved value that does not make sense, as the page says it: `kind` is `spaces`,
/// `unknown_courier`, `no_account`, `no_items`, `no_quantity`, `pages` or `no_weight`; `value`
/// is the text, code, shop, product or pages it is about.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ProblemView {
    batch: u8,
    order_id: String,
    kind: &'static str,
    field: Option<&'static str>,
    value: Option<String>,
}

impl From<Problem> for ProblemView {
    fn from(problem: Problem) -> Self {
        let (kind, field, value) = match problem.kind {
            ProblemKind::Spaces { field, value } => {
                ("spaces", Some(field_name(field)), Some(value))
            }
            ProblemKind::UnknownCourier { code } => ("unknown_courier", None, Some(code)),
            ProblemKind::NoAccount { shop } => ("no_account", None, Some(shop)),
            ProblemKind::NoItems => ("no_items", None, None),
            ProblemKind::NoQuantity { product } => ("no_quantity", None, Some(product)),
            ProblemKind::Pages { start, end } => ("pages", None, Some(format!("{start}-{end}"))),
            ProblemKind::NoWeight => ("no_weight", None, None),
        };
        Self {
            batch: problem.batch.get(),
            order_id: problem.order_id.as_str().to_string(),
            kind,
            field,
            value,
        }
    }
}

/// What reading a date's labels again found; a date of an older format is `Read` with nothing.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Found {
    /// Its labels read again: each field that differs, and the logos to name; none,
    /// the date matches them.
    Read {
        differences: Vec<DifferenceView>,
        unknown: Vec<UnknownView>,
        pages: Vec<PageView>,
    },
    /// Nothing to read: no batch was saved on it.
    NoBatch,
    /// Its PDFs were archived.
    Archived,
    /// These files of it were changed outside the program or are gone: its Day screen asks what to do.
    Changed { files: Vec<String> },
    /// A stored label PDF is missing.
    InputMissing { file: String },
    /// Its labels could not be read again, and why.
    NotRead { why: String },
    /// **Stop** ended the read before it was done: nothing was found.
    Stopped,
}

/// A courier logo the rules do not know: its orders keep their courier until the
/// owner names it. Pictures are PNG data URLs; none when the page could not be drawn.
#[derive(Debug, Serialize)]
pub struct UnknownView {
    /// The logo's hash.
    key: String,
    pages: usize,
    orders: usize,
    picture: Option<String>,
    page: Option<String>,
    /// The token of its page most like a tracking ID, for a new courier's form.
    tracking_id: Option<String>,
}

impl UnknownView {
    /// The unknowns of a date, each once over its batches, with their pictures.
    pub(crate) fn of(unseen: Vec<Unseen>, worker: &PdfWorker) -> Vec<Self> {
        let mut views: Vec<Self> = Vec::new();
        for mark in unseen {
            if let Some(view) = views.iter_mut().find(|view| view.key == mark.hash) {
                view.pages += mark.pages;
                view.orders += mark.order_ids.len();
                continue;
            }
            let picture = match &mark.page {
                Some((path, page)) => logo::band_picture(worker, path.clone(), *page, &mark.hash),
                None => None,
            };
            let page = (mark.page).and_then(|(path, page)| {
                logo::page_picture(worker, path, page, logo::PAGE_WIDTH, Some(&mark.hash))
            });
            views.push(Self {
                key: mark.hash,
                pages: mark.pages,
                orders: mark.order_ids.len(),
                picture,
                page,
                tracking_id: mark.tracking_id,
            });
        }
        views
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct DifferenceView {
    batch: u8,
    order_id: String,
    field: &'static str,
    saved: Option<String>,
    label: Option<String>,
}

impl DifferenceView {
    /// A courier is shown by its name.
    fn of(difference: Difference, workflows: &Workflows) -> Self {
        let named = |code: Option<String>| match difference.field {
            Field::Courier => code.map(|code| courier_name(&workflows.couriers, &code).to_string()),
            _ => code,
        };
        DifferenceView {
            batch: difference.batch.get(),
            order_id: difference.order_id.to_string(),
            field: field_name(difference.field),
            saved: named(difference.saved),
            label: named(difference.label),
        }
    }
}

/// A page that reads otherwise than it was saved, as the page says it. `kind` `order`: the page
/// reads as order `order_id` now, printed with order `with` (none: in no group PDF). `no_order`:
/// the saved order `order_id` reads as `reads` now: `packing_list`, `not_a_label`,
/// `no_order_id`, `other_order`, `part_of` or `copy_of` order `with`, or `nothing`.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct PageView {
    batch: u8,
    file: String,
    page: u16,
    kind: &'static str,
    order_id: String,
    reads: Option<&'static str>,
    with: Option<String>,
}

impl From<PageRead> for PageView {
    fn from(read: PageRead) -> Self {
        let (kind, order_id, reads, with) = match read.now {
            PageNow::Order {
                order_id,
                printed_with,
            } => ("order", order_id, None, printed_with),
            PageNow::NoOrder { order_id, reads } => {
                let (reads, with) = match reads {
                    Reads::LeftOut(reason) => (left_out_name(reason), None),
                    Reads::PartOf(other) => ("part_of", Some(other)),
                    Reads::CopyOf(other) => ("copy_of", Some(other)),
                    Reads::Nothing => ("nothing", None),
                };
                ("no_order", order_id, Some(reads), with)
            }
        };
        Self {
            batch: read.batch.get(),
            file: read.file,
            page: read.page,
            kind,
            order_id: order_id.to_string(),
            reads,
            with: with.map(|id| id.to_string()),
        }
    }
}

fn left_out_name(reason: PageReason) -> &'static str {
    match reason {
        PageReason::PackingList => "packing_list",
        PageReason::NotALabel => "not_a_label",
        PageReason::NoOrderId => "no_order_id",
        PageReason::OtherOrder => "other_order",
    }
}

fn field_name(field: Field) -> &'static str {
    match field {
        Field::OrderId => "order_id",
        Field::OtherOrderIds => "other_order_ids",
        Field::TrackingId => "tracking_id",
        Field::Courier => "courier",
        Field::Shop => "shop",
        Field::Province => "province",
        Field::City => "city",
        Field::District => "district",
        Field::Weight => "weight",
        Field::TotalQuantity => "total_quantity",
        Field::ShipBy => "ship_by",
        Field::Product => "product",
        Field::Variant => "variant",
        Field::Sku => "sku",
        Field::Quantity => "quantity",
        Field::Items => "items",
    }
}

/// How far a read is, as the `check-step` event sends it.
#[derive(Clone, Debug, Serialize)]
pub struct StepEvent {
    pdf: usize,
    pdfs: usize,
    page: usize,
    pages: usize,
}

impl From<CheckStep> for StepEvent {
    fn from(step: CheckStep) -> Self {
        let CheckStep {
            pdf,
            pdfs,
            page,
            pages,
        } = step;
        StepEvent {
            pdf,
            pdfs,
            page,
            pages,
        }
    }
}

/// The request of a read of `day`'s labels, with the rules in use.
fn request<'a>(
    worker: &'a PdfWorker,
    workflows: &'a Workflows,
    steps: Sender<CheckStep>,
    cancel: Arc<AtomicBool>,
) -> CheckRequest<'a> {
    CheckRequest {
        worker,
        workflows,
        accounts: &workflows.accounts,
        progress: steps,
        cancel,
    }
}

/// Check `day` as its files are on disk, without opening it on the Day screen: its labels read
/// again and compared with what was saved; nothing is written.
pub(crate) fn check_with_labels(
    state: &AppState,
    day: &str,
    steps: Sender<CheckStep>,
) -> Result<DateCheck, String> {
    // **Stop** sets the flag: the read ends at the next page.
    let cancel = state.check_stop().start();
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    let dir = state.with_data(|data| Ok(data.dir.clone()))?;
    let folder = DateFolder::new(&dir, date);
    let old_format = stale_schema(&folder).map_err(|e| e.to_string())?;
    if let Some(schema) = old_format {
        return Ok(DateCheck {
            found: Found::Read {
                differences: Vec::new(),
                unknown: Vec::new(),
                pages: Vec::new(),
            },
            problems: Vec::new(),
            old_format: Some(schema),
        });
    }
    let opened = open_date(&folder).map_err(|e| e.to_string())?;
    let with = |found: Found, files: Option<&DateFiles>| DateCheck {
        found,
        problems: files.map_or_else(Vec::new, |files| {
            let problems = value_problems(files.day(), &workflows.couriers, &workflows.accounts);
            problems.into_iter().map(ProblemView::from).collect()
        }),
        old_format: None,
    };
    if opened.files.damage().is_some() || !opened.files.writable() {
        let damaged = opened.files.damage().map(|damage| damage.file);
        let changed = opened.files.changed().iter().map(|changed| changed.file);
        let mut files: Vec<String> = damaged
            .into_iter()
            .chain(changed)
            .map(String::from)
            .collect();
        files.dedup();
        return Ok(with(Found::Changed { files }, None));
    }
    if opened.archived {
        return Ok(with(Found::Archived, Some(&opened.files)));
    }
    if opened.files.day().live.is_empty() {
        return Ok(with(Found::NoBatch, None));
    }
    if let Some(problem) = (opened.inputs.iter()).find(|input| input.state == InputState::Missing) {
        let file = problem.filename.clone();
        return Ok(with(Found::InputMissing { file }, Some(&opened.files)));
    }
    let read = state.with_worker(|worker| {
        let request = request(worker, &workflows, steps, cancel);
        check_labels(&request, &opened.files).map(|read| {
            let unknown = UnknownView::of(read.unseen, worker);
            (read.differences, unknown, read.pages)
        })
    });
    let found = match read? {
        Ok((differences, unknown, pages)) => Found::Read {
            differences: differences
                .into_iter()
                .map(|difference| DifferenceView::of(difference, &workflows))
                .collect(),
            unknown,
            pages: pages.into_iter().map(PageView::from).collect(),
        },
        Err(BatchError::Pdf(PdfError::Cancelled)) => Found::Stopped,
        Err(BatchError::InputChanged { file, .. }) => Found::InputMissing { file },
        // A stored input was whole when it was saved: nothing is still downloading.
        Err(BatchError::Pdf(PdfError::Open { path, .. })) => Found::NotRead {
            why: format!("{} is damaged and cannot be read as a PDF.", path.display()),
        },
        Err(error) => Found::NotRead {
            why: error.to_string(),
        },
    };
    Ok(with(found, Some(&opened.files)))
}

/// Check data's **Fix** of a date of an older format: its files written as this copy writes them,
/// what they never held read from its stored inputs; as **Migrate** does at start.
pub(crate) fn migrate_one(
    state: &AppState,
    day: &str,
    steps: Sender<CheckStep>,
) -> Result<Vec<String>, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    let dir = state.with_data(|data| match data.read_only {
        true => Err(READ_ONLY.to_string()),
        false => Ok(data.dir.clone()),
    })?;
    state.with_worker(|worker| {
        let request = request(worker, &workflows, steps, Arc::default());
        migrate_date(&request, &dir, date)
            .map(|after| after_save(&after))
            .map_err(|error| error.to_string())
    })?
}

/// What Check data's **Fix** of a date did: the values found written, and what failed after that;
/// or why its files written do not read (nothing kept).
#[derive(Debug, Serialize)]
pub struct FixView {
    written: bool,
    errors: Vec<String>,
}

/// Check data's **Fix** of a date whose orders differ from its labels: read again and the values
/// found written; what the verifier finds is noted on its batch.
pub(crate) fn fix(
    state: &AppState,
    day: &str,
    steps: Sender<CheckStep>,
) -> Result<FixView, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    state.write_data(|data, lock| {
        let open = data.day_to_write(date, lock)?;
        open.not_archived()?;
        let read = state.with_worker(|worker| {
            let request = request(worker, &workflows, steps, Arc::default());
            check_labels(&request, &open.files)
        })?;
        let read = read.map_err(|error| error.to_string())?;
        let outcome = commit_fix(&mut open.files, read.next).map_err(|error| error.to_string())?;
        let view = match outcome {
            FixOutcome::Committed { after_commit } => FixView {
                written: true,
                errors: after_save(&after_commit),
            },
            FixOutcome::Findings(findings) => FixView {
                written: false,
                errors: [findings.error_texts(), findings.warning_texts()].concat(),
            },
        };
        if view.written {
            state.summaries().refresh(open.files.day());
            data.read_only_dates.remove(&date);
        }
        Ok(view)
    })
}

/// Run `work` on its own thread, each step it sends emitted as `check-step`.
async fn with_steps<R: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&AppState, Sender<CheckStep>) -> Result<R, String> + Send + 'static,
) -> Result<R, String> {
    in_background(app, "the read", move |app, state| {
        let (steps, sent) = mpsc::channel::<CheckStep>();
        let window = app.clone();
        let forwarder = thread::spawn(move || {
            for step in sent {
                let _ = window.emit("check-step", StepEvent::from(step));
            }
        });
        let done = work(state, steps);
        let _ = forwarder.join();
        done
    })
    .await
}

/// **Stop**, or the page closed: the date being read ends at the next page.
#[tauri::command]
pub fn cancel_check(state: State<'_, AppState>) {
    state.check_stop().stop();
}

#[tauri::command]
pub async fn check_date(app: AppHandle, day: String) -> Result<DateCheck, String> {
    with_steps(app, move |state, steps| {
        check_with_labels(state, &day, steps)
    })
    .await
}

#[tauri::command]
pub async fn fix_date(app: AppHandle, day: String) -> Result<FixView, String> {
    with_steps(app, move |state, steps| fix(state, &day, steps)).await
}

#[tauri::command]
pub async fn migrate_day(app: AppHandle, day: String) -> Result<Vec<String>, String> {
    with_steps(app, move |state, steps| migrate_one(state, &day, steps)).await
}

#[cfg(test)]
mod tests {
    use packing_batch::{Difference, Field};
    use packing_engine::ids::{BatchId, OrderId};
    use packing_engine::workflows::load_bundled;

    use super::{DifferenceView, PageView, ProblemView};
    use packing_batch::{PageNow, PageRead, Problem, ProblemKind, Reads};
    use packing_engine::record::PageReason;

    #[test]
    fn a_page_that_reads_otherwise_is_sent_with_what_it_reads_as() {
        let view = |now| {
            serde_json::to_value(PageView::from(PageRead {
                batch: BatchId::FIRST,
                file: "labels_1.pdf".into(),
                page: 3,
                now,
            }))
            .unwrap()
        };
        let id = |id: &str| OrderId::new(id);
        let order = view(PageNow::Order {
            order_id: id("580000000000000005"),
            printed_with: Some(id("580000000000000001")),
        });
        assert_eq!(
            order,
            serde_json::json!({"batch": 1, "file": "labels_1.pdf", "page": 3, "kind": "order",
                "order_id": "580000000000000005", "reads": null, "with": "580000000000000001"})
        );
        let reads = |reads| {
            let view = view(PageNow::NoOrder {
                order_id: id("580000000000000003"),
                reads,
            });
            (
                view["kind"].clone(),
                view["reads"].clone(),
                view["with"].clone(),
            )
        };
        let named = [
            (
                Reads::LeftOut(PageReason::PackingList),
                "packing_list",
                None,
            ),
            (Reads::LeftOut(PageReason::NotALabel), "not_a_label", None),
            (Reads::LeftOut(PageReason::NoOrderId), "no_order_id", None),
            (Reads::LeftOut(PageReason::OtherOrder), "other_order", None),
            (
                Reads::PartOf(id("580000000000000002")),
                "part_of",
                Some("580000000000000002"),
            ),
            (
                Reads::CopyOf(id("580000000000000001")),
                "copy_of",
                Some("580000000000000001"),
            ),
            (Reads::Nothing, "nothing", None),
        ];
        for (now, name, with) in named {
            assert_eq!(
                reads(now),
                ("no_order".into(), name.into(), serde_json::json!(with))
            );
        }
    }

    #[test]
    fn a_value_to_look_at_is_sent_by_its_kind_and_what_it_is_about() {
        let view = |kind| {
            serde_json::to_value(ProblemView::from(Problem {
                batch: BatchId::FIRST,
                order_id: OrderId::new("580000000000000001"),
                kind,
            }))
            .unwrap()
        };
        let spaces = view(ProblemKind::Spaces {
            field: Field::City,
            value: "Kota ".into(),
        });
        assert_eq!(
            spaces,
            serde_json::json!({
                "batch": 1, "order_id": "580000000000000001", "kind": "spaces",
                "field": "city", "value": "Kota "
            })
        );
        let pages = view(ProblemKind::Pages { start: 3, end: 9 });
        assert_eq!(
            (pages["kind"].as_str(), pages["value"].as_str()),
            (Some("pages"), Some("3-9"))
        );
        for (kind, name) in [
            (
                ProblemKind::UnknownCourier { code: "zzz".into() },
                "unknown_courier",
            ),
            (
                ProblemKind::NoAccount {
                    shop: "Toko".into(),
                },
                "no_account",
            ),
            (ProblemKind::NoItems, "no_items"),
            (
                ProblemKind::NoQuantity {
                    product: "Spion".into(),
                },
                "no_quantity",
            ),
            (ProblemKind::NoWeight, "no_weight"),
        ] {
            assert_eq!(view(kind)["kind"], name);
        }
    }

    #[test]
    fn a_courier_that_differs_is_shown_by_its_name() {
        let difference = Difference {
            batch: BatchId::FIRST,
            order_id: OrderId::new("580000000000000001"),
            field: Field::Courier,
            saved: None,
            label: Some("spx".to_string()),
        };
        assert_eq!(
            DifferenceView::of(difference, &load_bundled()),
            DifferenceView {
                batch: 1,
                order_id: "580000000000000001".to_string(),
                field: "courier",
                saved: None,
                label: Some("SPX".to_string()),
            }
        );
    }
}
