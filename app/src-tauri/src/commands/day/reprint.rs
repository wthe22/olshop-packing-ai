//! The Reprint screen (reprint.md): which order each page of a group PDF is of, a page drawn to look
//! at, and the pages that did not print properly as one PDF for the print preview. Nothing is kept.

use std::num::NonZeroUsize;

use packing_store::orders_of;
use serde::Serialize;
use tauri::ipc::Response;
use tauri::{AppHandle, Manager};

use super::{date_of, output_path};
use crate::AppState;
use crate::commands::batch::logo::page_picture;

/// The width a page is drawn at, in pixels: sharp as tall as a large window shows it.
const PAGE_WIDTH: u32 = 1200;

/// An order of a group PDF, and the pages it fills there, counted from 1.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct PagesOf {
    pub(crate) order_id: String,
    pub(crate) tracking_id: Option<String>,
    pub(crate) first_page: u16,
    pub(crate) last_page: u16,
}

/// The orders of group PDF `file`, in the order of its pages.
pub(crate) fn orders_in(state: &AppState, day: &str, file: &str) -> Result<Vec<PagesOf>, String> {
    let date = date_of(day)?;
    let orders = state.with_data(|data| Ok(orders_of(data.open_day(date)?.files.day())))?;
    let held = orders.into_iter().filter(|order| order.file == file);
    let view = held.map(|order| PagesOf {
        order_id: order.order.order_id.to_string(),
        tracking_id: order.order.tracking_id.map(|id| id.to_string()),
        first_page: *order.file_pages.start(),
        last_page: *order.file_pages.end(),
    });
    Ok(view.collect())
}

/// `page` of group PDF `file` drawn whole, as a PNG data URL; none when it cannot be drawn.
pub(crate) fn picture(
    state: &AppState,
    day: &str,
    file: &str,
    page: NonZeroUsize,
) -> Result<Option<String>, String> {
    let path = output_path(state, day, file)?;
    state.with_worker(|worker| page_picture(worker, path, page.get() - 1, PAGE_WIDTH, None))
}

pub(crate) fn reprint(
    state: &AppState,
    day: &str,
    file: &str,
    pages: &[NonZeroUsize],
) -> Result<Vec<u8>, String> {
    let path = output_path(state, day, file)?;
    state
        .with_worker(|worker| packing_batch::reprint(worker, &path, pages))?
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn reprint_orders(
    app: AppHandle,
    day: String,
    file: String,
) -> Result<Vec<PagesOf>, String> {
    tauri::async_runtime::spawn_blocking(move || orders_in(&app.state::<AppState>(), &day, &file))
        .await
        .map_err(|error| format!("the reprint task stopped: {error}"))?
}

#[tauri::command]
pub async fn reprint_page(
    app: AppHandle,
    day: String,
    file: String,
    page: NonZeroUsize,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        picture(&app.state::<AppState>(), &day, &file, page)
    })
    .await
    .map_err(|error| format!("the reprint task stopped: {error}"))?
}

/// `pages`, counted from 1, of group PDF `file`, which `print_output` made ready.
#[tauri::command]
pub async fn reprint_pdf(
    app: AppHandle,
    day: String,
    file: String,
    pages: Vec<NonZeroUsize>,
) -> Result<Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        reprint(&app.state::<AppState>(), &day, &file, &pages).map(Response::new)
    })
    .await
    .map_err(|error| format!("the reprint task stopped: {error}"))?
}
