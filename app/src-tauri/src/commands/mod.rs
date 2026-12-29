//! The window commands, grouped by screen. Each command is a thin wrapper over a plain function the
//! tests call; `content_run` is what the Sort and Day screens share.

use tauri::{AppHandle, Manager};

use crate::AppState;

pub mod accounts;
pub mod archive;
pub mod batch;
pub mod changes;
mod content_run;
pub mod couriers;
pub mod day;
pub mod item_names;
pub mod migrate;
pub mod panel;
pub mod parse_rules;
pub mod profiles;
pub mod range;
pub mod read_only;
pub mod reminders;
pub mod rules;
pub mod search;
pub mod start;
pub mod unfinished;

/// Run `work` on a thread of its own, so a long command holds up neither the window nor another
/// command; `what` names it when its thread ends without an answer.
pub(crate) async fn in_background<T, E>(
    app: AppHandle,
    what: &str,
    work: impl FnOnce(&AppHandle, &AppState) -> Result<T, E> + Send + 'static,
) -> Result<T, E>
where
    T: Send + 'static,
    E: From<String> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || work(&app, &app.state::<AppState>()))
        .await
        .map_err(|error| E::from(format!("{what} stopped: {error}")))?
}
