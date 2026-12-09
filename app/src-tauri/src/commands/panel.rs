//! The side panel (panel.md): the dates of the data folder, and for the months it shows each date's
//! orders of every account from the date's summary, and whether it is archived. Only those months'
//! summaries are read, the first time they are shown.

use jiff::civil::Date;
use packing_store::dates;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::{AppState, today};

#[derive(Serialize)]
pub struct PanelView {
    /// Newest first; today is always listed.
    dates: Vec<DateRow>,
}

#[derive(Serialize)]
pub struct DateRow {
    date: String,
    today: bool,
    /// Its saved orders, from its summary; none outside the months shown.
    orders: Option<usize>,
    /// Its files are damaged: it opens for viewing only.
    damaged: bool,
    /// The date's folder, for *Open folder*; none before its first commit.
    folder: Option<String>,
    /// Its PDFs were removed (archive.md).
    archived: bool,
}

/// A month the panel shows, as the window names it (`2026-12`).
fn month_of(key: &str) -> Result<(i16, i8), String> {
    let first: Date = format!("{key}-01")
        .parse()
        .map_err(|_| format!("Not a month: {key}"))?;
    Ok((first.year(), first.month()))
}

/// The panel's list, the summaries of the dates of `months` read first.
pub(crate) fn panel(state: &AppState, months: &[String]) -> Result<PanelView, String> {
    let today = today();
    let shown = months
        .iter()
        .map(|key| month_of(key))
        .collect::<Result<Vec<_>, String>>()?;
    let (mut folders, data_dir) = state.with_data(|data| {
        let folders = dates(&data.dir).map_err(|error| error.to_string())?;
        Ok((folders, data.dir.clone()))
    })?;
    let today_has_folder = folders.contains(&today);
    if !today_has_folder {
        folders.push(today);
    }
    folders.sort_unstable_by(|a, b| b.cmp(a));
    let is_shown = |date: &Date| shown.contains(&(date.year(), date.month()));
    let to_read: Vec<Date> = folders.iter().copied().filter(is_shown).collect();
    state
        .summaries()
        .read(&to_read)
        .map_err(|error| error.to_string())?;
    let dates = state.summaries().with(|summaries| {
        folders
            .into_iter()
            .map(|date| {
                let read = is_shown(&date);
                DateRow {
                    date: date.to_string(),
                    today: date == today,
                    orders: summaries.orders(date).filter(|_| read),
                    damaged: read && summaries.damaged.contains_key(&date),
                    folder: (date != today || today_has_folder)
                        .then(|| data_dir.join(date.to_string()).display().to_string()),
                    archived: read && summaries.archived(&data_dir, date),
                }
            })
            .collect()
    });
    Ok(PanelView { dates })
}

/// The panel's list, on its own thread: the first look at a month reads its dates.
#[tauri::command]
pub async fn panel_dates(app: AppHandle, months: Vec<String>) -> Result<PanelView, String> {
    tauri::async_runtime::spawn_blocking(move || panel(&app.state::<AppState>(), &months))
        .await
        .map_err(|error| format!("the panel stopped: {error}"))?
}
