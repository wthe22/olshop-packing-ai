//! Search (search.md): saved orders found by a filter, read date by date from disk and handed to the
//! window a page at a time, each with where it came from and the reprints that printed it again;
//! every order found exported into a CSV file. Reprint is [`reprint`].

mod export;
pub mod reprint;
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
use packing_store::{FoundOrder, ReprintMark};
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};

use crate::commands::day::date_of;
use crate::settings;
use crate::summaries::Progress;
use crate::{AppState, Stops};

#[cfg(test)]
pub(crate) use export::export as export_csv;
#[cfg(test)]
pub(crate) use reprint::{
    ReprintChoice, Selection, reprint_orders, reprinted_orders, selected, selection,
};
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
        let (from, to) = (date_of(&self.from)?, date_of(&self.to)?);
        if from > to {
            return Err(format!(
                "The dates run backwards: {} is after {}.",
                self.from, self.to
            ));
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

#[derive(Serialize)]
pub struct OrderRow {
    day: String,
    order_id: String,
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
    /// `<batch>-<code>`.
    group: String,
    /// The group's name in the batch's sort rule, `Sepatu`.
    group_name: String,
    /// The group PDF's file name, for *Open*.
    file: String,
    /// The pages the order fills in that group PDF, counted from 1.
    first_page: u16,
    last_page: u16,
    /// The batch's last save, `09:12`.
    batch_time: String,
    /// The input PDF it was read from, by the name it had when it was chosen, its short hash, and its
    /// pages there.
    input: String,
    input_hash: String,
    input_first_page: u16,
    input_last_page: u16,
    /// The reprints that printed it again, oldest first.
    reprints: Vec<ReprintMarkView>,
    /// Its date is archived: it is not reprinted and its group PDF is not opened.
    archived: bool,
    /// A newer batch of its date saved the order again, its shipping changed: this copy has no
    /// tick.
    saved_again: Option<BatchId>,
    /// Its group PDF is not in the date folder (Archive's *Output PDFs only*): **Open** shows its
    /// label PDF, `stored_input`, at its first page there.
    opens_input: bool,
    stored_input: String,
}

#[derive(Serialize)]
pub struct ReprintMarkView {
    /// The date the reprint was made on.
    day: String,
    number: u8,
}

#[derive(Serialize)]
pub struct ItemView {
    name: String,
    /// Empty for none.
    variant: String,
    quantity: u16,
    sku: Option<String>,
}

/// The receiver's province, city and district as the label prints them; none where it prints none.
#[derive(Serialize)]
pub struct AreaView {
    province: Option<String>,
    city: Option<String>,
    district: Option<String>,
}

fn data_dir(state: &AppState) -> Result<std::path::PathBuf, String> {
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
    marks: Vec<ReprintMark>,
    couriers: &[Courier],
    accounts: &[Account],
    date: &OnDate,
) -> OrderRow {
    let saved = &order.order;
    let archived = date.archived;
    let opens_input = !archived && !date.dir.join(&order.file).is_file();
    OrderRow {
        day: order.date.to_string(),
        order_id: saved.order_id.to_string(),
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
        group: format!("{}-{}", order.batch, saved.group),
        group_name: order.group_name.clone(),
        file: order.file.clone(),
        first_page: *order.file_pages.start(),
        last_page: *order.file_pages.end(),
        batch_time: order.batch_time.zoned().strftime("%H:%M").to_string(),
        input: order.input.clone(),
        input_hash: order.input_hash.clone(),
        input_first_page: saved.page_start,
        input_last_page: saved.page_end,
        reprints: marks
            .into_iter()
            .map(|mark| ReprintMarkView {
                day: mark.date.to_string(),
                number: mark.number,
            })
            .collect(),
        archived,
        saved_again: order.saved_again,
        opens_input,
        stored_input: order.stored_input.clone(),
    }
}

/// The reprints that printed each of `orders` again: those made on its date or later, whose summaries
/// are read first.
pub(crate) fn marks_of(
    state: &AppState,
    orders: &[FoundOrder],
) -> Result<Vec<Vec<ReprintMark>>, String> {
    let Some(earliest) = orders.iter().map(|order| order.date).min() else {
        return Ok(Vec::new());
    };
    state
        .summaries()
        .read_since(earliest)
        .map_err(|error| error.to_string())?;
    Ok(state.summaries().with(|summaries| {
        orders
            .iter()
            .map(|order| summaries.reprints_of(&order.order.order_id, order.date))
            .collect()
    }))
}

/// The rows of the orders a query found on one date.
fn rows_of(state: &AppState, query: &Query, found: &DateFound) -> Result<Vec<OrderRow>, String> {
    let marks = marks_of(state, &found.orders)?;
    Ok(found
        .orders
        .iter()
        .zip(marks)
        .map(|(order, marks)| {
            row(
                order,
                marks,
                &query.couriers,
                &query.accounts,
                &OnDate {
                    archived: found.archived,
                    dir: &found.dir,
                },
            )
        })
        .collect())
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
    page_of(state, &walk, stop, news)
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
    page_of(state, &walk, stop, news)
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
    state: &AppState,
    walk: &Mutex<Walk>,
    stop: &AtomicBool,
    news: impl FnMut(News),
) -> Result<PageView, String> {
    let mut walk = walk.lock().unwrap();
    let query = walk.query();
    walk.page(stop, |found| rows_of(state, &query, found), news)
}

/// Run `work` on a thread of its own with a new stop flag of `stops`, so the window can show its
/// progress and **Cancel** it.
async fn on_thread<R: Send + 'static>(
    app: AppHandle,
    stops: fn(&AppState) -> &Stops,
    work: impl FnOnce(&AppState, &AtomicBool) -> Result<R, String> + Send + 'static,
) -> Result<R, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let stop = stops(&state).start();
        work(&state, &stop)
    })
    .await
    .map_err(|error| format!("the search task stopped: {error}"))?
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

/// **Cancel** while searching, exporting or gathering a reprint.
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
