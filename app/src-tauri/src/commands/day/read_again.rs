//! **Read labels again** and the Check data page: a date's files written again from its stored
//! label PDFs, each order that differs from what its labels give now, with its progress, the
//! courier logos the rules do not know, with the label page each is on, the pages that read
//! otherwise than they were saved, and the batches saved with no label order, which **Fix** gives
//! the legacy order.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Sender};
use std::thread;

use packing_batch::{
    BatchError, Difference, Field, PageNow, PageRead, Problem, ProblemKind, ReadAgainOutcome,
    ReadAgainRequest, ReadAgainStep, Reads, Unseen, commit_read_again, read_labels_again,
    value_problems, without_label_order, write_legacy_orders,
};
use packing_engine::record::PageReason;
use packing_engine::workflows::{Workflows, courier_name};
use packing_pdf::PdfError;
use packing_pdf::worker::PdfWorker;
use packing_store::{DateFiles, DateFolder, InputState, OperationKind, open_date, stale_schema};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use super::date_of;
use crate::commands::batch::logo;
use crate::{AppState, settings};

/// What checking a date found (Check data page).
#[derive(Debug, Serialize)]
pub struct DateCheck {
    #[serde(flatten)]
    found: Found,
    /// The batches saved with no label order (before v0.10): they print in the legacy order until
    /// **Fix** writes it in. None for a date changed outside the program.
    no_label_order: Vec<u8>,
    /// The saved values that open but do not make sense; none for a date changed outside the
    /// program.
    problems: Vec<ProblemView>,
    /// The older schema its `day.toml` names (`3.0`), which **Fix** migrates; none when it is the
    /// latest.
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

/// What reading a date's labels again found.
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
    /// A file of it was changed outside the program: its Day screen asks what to do.
    Changed,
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
            let page = (mark.page)
                .and_then(|(path, page)| logo::page_picture(worker, path, page, Some(&mark.hash)));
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

/// How far a read is, as the `read-again-step` event sends it.
#[derive(Clone, Debug, Serialize)]
pub struct StepEvent {
    pdf: usize,
    pdfs: usize,
    page: usize,
    pages: usize,
}

impl From<ReadAgainStep> for StepEvent {
    fn from(step: ReadAgainStep) -> Self {
        let ReadAgainStep {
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

/// Check `day` as its files are on disk, without opening it on the Day screen: its labels read
/// again and compared with what was saved; nothing is written.
pub(crate) fn check_with_labels(
    state: &AppState,
    day: &str,
    steps: Sender<ReadAgainStep>,
) -> Result<DateCheck, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    let accounts = settings::accounts(state.program())?;
    let dir = state.with_data(|data| Ok(data.dir.clone()))?;
    let folder = DateFolder::new(&dir, date);
    let old_format = stale_schema(&folder).map_err(|e| e.to_string())?;
    let opened = open_date(&folder).map_err(|e| e.to_string())?;
    let with = |found: Found, files: Option<&DateFiles>| DateCheck {
        found,
        no_label_order: files.map_or_else(Vec::new, |files| {
            let batches = without_label_order(files);
            batches.iter().map(|batch| batch.get()).collect()
        }),
        problems: files.map_or_else(Vec::new, |files| {
            let problems = value_problems(files.day(), &workflows.couriers, &accounts);
            problems.into_iter().map(ProblemView::from).collect()
        }),
        old_format: old_format.clone(),
    };
    if opened.files.damage().is_some() || !opened.files.writable() {
        return Ok(with(Found::Changed, None));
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
    // **Stop** sets the flag: the read ends at the next page.
    let cancel = Arc::new(AtomicBool::new(false));
    state.set_cancel(cancel.clone());
    let read = state.with_worker(|worker| {
        let request = ReadAgainRequest {
            worker,
            workflows: &workflows,
            accounts: &accounts,
            progress: steps,
            cancel,
        };
        read_labels_again(&request, &opened.files).map(|read| {
            let unknown = UnknownView::of(read.unseen, worker);
            (read.differences, unknown, read.pages)
        })
    });
    state.clear_cancel();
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
        // Nothing is written on a check, so the error's last words are left out.
        Err(BatchError::NotReadAgain { batch, why }) => Found::NotRead {
            why: format!("batch {batch} cannot be read again: {why}"),
        },
        Err(error) => Found::NotRead {
            why: error.to_string(),
        },
    };
    Ok(with(found, Some(&opened.files)))
}

/// Check data's **Fix** of a date's label orders: the legacy order written into each batch saved
/// with none, so it prints as before; the date's labels are not read.
pub(crate) fn fix_label_orders(state: &AppState, day: &str) -> Result<(), String> {
    let date = date_of(day)?;
    state.write_data(|data, lock| {
        let open = data.day_to_write(date, lock)?;
        write_legacy_orders(&mut open.files).map_err(|error| error.to_string())?;
        state.summaries().refresh(open.files.day());
        Ok(())
    })
}

#[tauri::command]
pub fn write_label_orders(state: State<'_, AppState>, day: String) -> Result<(), String> {
    fix_label_orders(&state, &day)
}

/// Check data's **Fix** of a date of an older format: its files written again as this copy
/// writes them, as **Migrate** does.
pub(crate) fn migrate_one(state: &AppState, day: &str) -> Result<(), String> {
    let date = date_of(day)?;
    state.write_data(|data, lock| {
        let open = data.day_to_write(date, lock)?;
        let same = open.files.day().clone();
        open.files
            .change(OperationKind::Migrate, same)
            .map_err(|error| error.to_string())
    })
}

#[tauri::command]
pub fn migrate_day(state: State<'_, AppState>, day: String) -> Result<(), String> {
    migrate_one(&state, &day)
}

/// What **Read labels again** did: the files written, or the verifier's findings (nothing kept).
#[derive(Debug, Serialize)]
pub struct ReadAgainView {
    written: bool,
    errors: Vec<String>,
}

pub(crate) fn read_again(
    state: &AppState,
    day: &str,
    steps: Sender<ReadAgainStep>,
) -> Result<ReadAgainView, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    let accounts = settings::accounts(state.program())?;
    state.write_data(|data, lock| {
        let open = data.day_to_write(date, lock)?;
        open.not_archived()?;
        let read = state.with_worker(|worker| {
            let request = ReadAgainRequest {
                worker,
                workflows: &workflows,
                accounts: &accounts,
                progress: steps,
                cancel: Arc::default(),
            };
            read_labels_again(&request, &open.files)
        })?;
        let read = read.map_err(|error| error.to_string())?;
        let outcome =
            commit_read_again(&mut open.files, read.next).map_err(|error| error.to_string())?;
        let view = match outcome {
            ReadAgainOutcome::Committed { .. } => ReadAgainView {
                written: true,
                errors: Vec::new(),
            },
            ReadAgainOutcome::Findings(findings) => ReadAgainView {
                written: false,
                errors: findings
                    .errors
                    .into_iter()
                    .chain(findings.warnings)
                    .collect(),
            },
        };
        if view.written {
            state.summaries().refresh(open.files.day());
            data.read_only_dates.remove(&date);
        }
        Ok(view)
    })
}

/// Run `work` on its own thread, each step it sends emitted as `read-again-step`.
async fn with_steps<R: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&AppState, Sender<ReadAgainStep>) -> Result<R, String> + Send + 'static,
) -> Result<R, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (steps, sent) = mpsc::channel::<ReadAgainStep>();
        let window = app.clone();
        let forwarder = thread::spawn(move || {
            for step in sent {
                let _ = window.emit("read-again-step", StepEvent::from(step));
            }
        });
        let done = work(&app.state::<AppState>(), steps);
        let _ = forwarder.join();
        done
    })
    .await
    .map_err(|error| format!("the read stopped: {error}"))?
}

#[tauri::command]
pub async fn check_date(app: AppHandle, day: String) -> Result<DateCheck, String> {
    with_steps(app, move |state, steps| {
        check_with_labels(state, &day, steps)
    })
    .await
}

#[tauri::command]
pub async fn read_labels_again_of(app: AppHandle, day: String) -> Result<ReadAgainView, String> {
    with_steps(app, move |state, steps| read_again(state, &day, steps)).await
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
