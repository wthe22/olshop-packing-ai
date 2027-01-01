//! Search (search.md): saved orders found by a filter, read date by date from disk and handed to the
//! window a page at a time, each with where it came from; every order found exported into a CSV
//! file.

mod export;
mod walk;

use std::ops::RangeInclusive;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use jiff::civil::Date;
use packing_engine::accounts::Account;
use packing_engine::ids::BatchId;
use packing_engine::record::Weight;
use packing_engine::rules::parse_filter;
use packing_engine::workflows::{Courier, courier_name};
use packing_store::FoundOrder;
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, State};

use crate::commands::day::date_of;
use crate::commands::in_background;
use crate::settings;
use crate::summaries::Progress;
use crate::{AppState, Stops};

#[cfg(test)]
pub(crate) use export::export as export_csv;
pub(crate) use walk::{DateFound, Query, Walk};
pub use walk::{News, PageView};

/// What a search stopped by **Cancel**, or by a newer search, returns.
pub(crate) const STOPPED: &str = "The search was stopped.";

/// The dates a search or a summary covers, both ends included, as `2026-10-07`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct DateRange {
    pub(crate) from: String,
    pub(crate) to: String,
}

impl DateRange {
    pub(crate) fn dates(&self) -> Result<RangeInclusive<Date>, String> {
        // A date box holds a whole date, or nothing once it is cleared.
        let date = |text: &str| date_of(text).map_err(|_| "Fill in both dates.".to_string());
        let (from, to) = (date(&self.from)?, date(&self.to)?);
        if from > to {
            return Err("The first date is after the last date.".to_string());
        }
        Ok(from..=to)
    }
}

/// What the owner asked a search for: the filter as written, the dates (every date when none) and
/// the way they are walked.
pub(crate) struct Asked<'a> {
    pub(crate) filter: &'a str,
    pub(crate) range: Option<&'a DateRange>,
    pub(crate) newest_first: bool,
}

/// Where a saved order is printed, and what its page's link and **Open** show.
#[derive(Debug, Serialize)]
pub struct PrintedAt {
    day: String,
    /// Its batch's last save, `09:12`.
    batch_time: String,
    /// `<batch>-<code>`.
    group: String,
    /// The group's name in the batch's sort rule, `Sepatu`.
    group_name: String,
    /// The group PDF's file name, for *Open*.
    file: String,
    /// The pages the order fills in that group PDF, counted from 1.
    first_page: u16,
    last_page: u16,
    /// Its date is archived: its group PDF is not opened.
    archived: bool,
    /// Its group PDF is not in the date folder (Archive's *Output PDFs only*): **Open** shows its
    /// label PDF, `stored_input`, at its first page there.
    opens_input: bool,
    stored_input: String,
    input_first_page: u16,
}

impl PrintedAt {
    /// `dir` is the date's folder, where the group PDF is looked for.
    pub(crate) fn of(order: &FoundOrder, archived: bool, dir: &Path) -> Self {
        PrintedAt {
            day: order.date.to_string(),
            batch_time: order.batch_time.zoned().strftime("%H:%M").to_string(),
            group: format!("{}-{}", order.batch, order.order.group),
            group_name: order.group_name.clone(),
            file: order.file.clone(),
            first_page: *order.file_pages.start(),
            last_page: *order.file_pages.end(),
            archived,
            opens_input: !archived && !dir.join(&order.file).is_file(),
            stored_input: order.stored_input.clone(),
            input_first_page: order.order.page_start,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct OrderRow {
    #[serde(flatten)]
    at: PrintedAt,
    order_id: String,
    other_order_ids: Vec<String>,
    account: String,
    /// The listed shop its label shows; none when the label printed no sender.
    shop: Option<String>,
    tracking_id: Option<String>,
    /// The courier's name; none when no courier was named.
    courier: Option<String>,
    items: Vec<ItemView>,
    /// The date the slip says to ship by, `2026-10-08`.
    ship_by: Option<String>,
    /// The `Qty Total` the slip prints; none on the Shopee-style slip.
    total_quantity: Option<u16>,
    area: AreaView,
    weight: Weight,
    batch: BatchId,
    /// The input PDF it was read from, by the name it had when it was chosen, its short hash, and the
    /// last of its pages there.
    input: String,
    input_hash: String,
    input_last_page: u16,
    /// A newer batch of its date saved the order again, its shipping changed.
    saved_again: Option<BatchId>,
}

#[derive(Debug, Serialize)]
pub struct ItemView {
    name: String,
    /// Empty for none.
    variant: String,
    quantity: u16,
    sku: Option<String>,
}

/// The receiver's province, city and district as the label prints them; none where it prints none.
#[derive(Debug, Serialize)]
pub struct AreaView {
    province: Option<String>,
    city: Option<String>,
    district: Option<String>,
}

pub(crate) fn data_dir(state: &AppState) -> Result<std::path::PathBuf, String> {
    state.with_data(|data| Ok(data.dir.clone()))
}

/// What a row needs of its order's date: whether it is archived, and its folder, where its group PDF
/// is looked for.
pub(crate) struct OnDate<'a> {
    pub(crate) archived: bool,
    pub(crate) dir: &'a std::path::Path,
}

pub(crate) fn row(
    order: &FoundOrder,
    couriers: &[Courier],
    accounts: &[Account],
    date: &OnDate,
) -> OrderRow {
    let saved = &order.order;
    OrderRow {
        at: PrintedAt::of(order, date.archived, date.dir),
        order_id: saved.order_id.to_string(),
        other_order_ids: saved
            .other_ids
            .ids
            .iter()
            .map(ToString::to_string)
            .collect(),
        account: order.account(accounts).to_string(),
        shop: saved.shop.clone(),
        tracking_id: saved.tracking_id.as_ref().map(ToString::to_string),
        courier: saved
            .courier
            .as_ref()
            .map(|code| courier_name(couriers, code.as_str()).to_string()),
        items: order
            .items
            .iter()
            .map(|item| ItemView {
                name: item.name.clone(),
                variant: item.variant.clone(),
                quantity: item.quantity,
                sku: item.sku.clone(),
            })
            .collect(),
        ship_by: saved.ship_by_date.map(|date| date.to_string()),
        total_quantity: saved.total_quantity,
        area: AreaView {
            province: saved.area.province.clone(),
            city: saved.area.city.clone(),
            district: saved.area.district.clone(),
        },
        weight: saved.weight,
        batch: order.batch,
        input: order.input.clone(),
        input_hash: order.input_hash.clone(),
        input_last_page: saved.page_end,
        saved_again: order.saved_again,
    }
}

/// The rows of the orders a query found on one date.
fn rows_of(query: &Query, found: &DateFound) -> Vec<OrderRow> {
    found
        .orders
        .iter()
        .map(|order| {
            row(
                order,
                &query.couriers,
                &query.accounts,
                &OnDate {
                    archived: found.archived,
                    dir: &found.dir,
                },
            )
        })
        .collect()
}

/// A new search: its first page.
pub(crate) fn search(
    state: &AppState,
    asked: &Asked,
    stop: &AtomicBool,
    news: impl FnMut(News),
) -> Result<PageView, String> {
    let filter = parse_filter(asked.filter).map_err(|error| error.to_string())?;
    let (_, workflows) = settings::workflows(state.program())?;
    let range = asked.range.map(DateRange::dates).transpose()?;
    let query = Query::new(
        filter,
        range,
        asked.newest_first,
        &workflows,
        &data_dir(state)?,
    )?;
    let walk = Arc::new(Mutex::new(walk_of(query)));
    *state.search().lock().unwrap() = Some(walk.clone());
    page_of(&walk, stop, news)
}

#[cfg(not(test))]
fn walk_of(query: Query) -> Walk {
    Walk::new(query)
}

/// The tests' pages hold two orders, so a few saved orders make several pages.
#[cfg(test)]
fn walk_of(query: Query) -> Walk {
    Walk::sized(query, 2)
}

/// The next page of the search shown.
pub(crate) fn more(
    state: &AppState,
    stop: &AtomicBool,
    news: impl FnMut(News),
) -> Result<PageView, String> {
    let walk = shown(state)?;
    page_of(&walk, stop, news)
}

fn shown(state: &AppState) -> Result<Arc<Mutex<Walk>>, String> {
    let shown = state.search().lock().unwrap().clone();
    shown.ok_or_else(|| "No search is shown; search again.".to_string())
}

/// What the search shown looks for.
pub(crate) fn shown_query(state: &AppState) -> Result<Arc<Query>, String> {
    Ok(shown(state)?.lock().unwrap().query())
}

fn page_of(
    walk: &Mutex<Walk>,
    stop: &AtomicBool,
    news: impl FnMut(News),
) -> Result<PageView, String> {
    let mut walk = walk.lock().unwrap();
    let query = walk.query();
    walk.page(stop, |found| rows_of(&query, found), news)
}

/// Run `work` on a thread of its own with a new stop flag of `stops`, so the window can show its
/// progress and **Cancel** it.
async fn on_thread<R: Send + 'static>(
    app: AppHandle,
    stops: fn(&AppState) -> &Stops,
    work: impl FnOnce(&AppState, &AtomicBool) -> Result<R, String> + Send + 'static,
) -> Result<R, String> {
    in_background(app, "the search task", move |_, state| {
        let stop = stops(state).start();
        work(state, &stop)
    })
    .await
}

/// **Search**: the first page, each date's orders sent on `news` as it is read.
#[tauri::command]
pub async fn search_orders(
    app: AppHandle,
    filter: String,
    range: Option<DateRange>,
    newest_first: bool,
    news: Channel<News>,
) -> Result<PageView, String> {
    on_thread(app, AppState::search_stop, move |state, stop| {
        let asked = Asked {
            filter: &filter,
            range: range.as_ref(),
            newest_first,
        };
        search(state, &asked, stop, |told| {
            let _ = news.send(told);
        })
    })
    .await
}

/// The list scrolled near its end: the next page.
#[tauri::command]
pub async fn search_more(app: AppHandle, news: Channel<News>) -> Result<PageView, String> {
    on_thread(app, AppState::search_stop, move |state, stop| {
        more(state, stop, |told| {
            let _ = news.send(told);
        })
    })
    .await
}

/// **Cancel** while searching or exporting.
#[tauri::command]
pub fn search_cancel(state: State<'_, AppState>) {
    state.search_stop().stop();
}

/// Search closed: its walk is dropped.
#[tauri::command]
pub fn search_close(state: State<'_, AppState>) {
    state.search_stop().stop();
    *state.search().lock().unwrap() = None;
}

/// **Export**: every order the search shown finds, into `path`.
#[tauri::command]
pub async fn search_export(
    app: AppHandle,
    path: String,
    progress: Channel<Progress>,
) -> Result<(), String> {
    on_thread(app, AppState::search_stop, move |state, stop| {
        let query = shown_query(state)?;
        export::export(&query, Path::new(&path), stop, |told| {
            let _ = progress.send(told);
        })
    })
    .await
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::Ordering;

    use super::*;

    #[test]
    fn a_new_search_stops_the_one_before_and_cancel_stops_the_last() {
        let state = AppState::new(PathBuf::new());
        let first = state.search_stop().start();
        let second = state.search_stop().start();
        assert!(first.load(Ordering::Relaxed));
        assert!(!second.load(Ordering::Relaxed));
        state.search_stop().stop();
        assert!(second.load(Ordering::Relaxed));
    }
}
