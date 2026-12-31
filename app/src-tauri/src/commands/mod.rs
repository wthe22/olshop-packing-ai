//! The window commands, grouped by screen. Each command is a thin wrapper over a plain function the
//! tests call; `content_run` is what the Sort and Day screens share.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;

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

/// The most threads [`side_by_side`] uses: more would only wait for the same disk.
const THREADS: usize = 4;

/// `look` at each of `items` on a few threads, the answers in the items' order; `done` is told on this
/// thread how many are ready, after each.
pub(crate) fn side_by_side<T: Sync, R: Send>(
    items: &[T],
    look: impl Fn(&T) -> R + Sync,
    mut done: impl FnMut(usize),
) -> Vec<R> {
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let next = AtomicUsize::new(0);
    let (answer, answers) = mpsc::channel();
    let mut ready: Vec<(usize, R)> = Vec::with_capacity(items.len());
    thread::scope(|scope| {
        for _ in 0..threads.min(THREADS).min(items.len()) {
            let (answer, next, look) = (answer.clone(), &next, &look);
            scope.spawn(move || {
                while let Some((at, item)) = {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    items.get(at).map(|item| (at, item))
                } {
                    let _ = answer.send((at, look(item)));
                }
            });
        }
        drop(answer);
        for one in answers {
            ready.push(one);
            done(ready.len());
        }
    });
    ready.sort_unstable_by_key(|(at, _)| *at);
    ready.into_iter().map(|(_, answer)| answer).collect()
}

#[cfg(test)]
mod tests {
    use super::side_by_side;

    #[test]
    fn answers_come_in_the_items_order_and_each_is_told() {
        let items: Vec<u64> = (0..50).collect();
        let mut told = Vec::new();
        let slow_first = |item: &u64| {
            std::thread::sleep(std::time::Duration::from_micros(500 - item * 10));
            item * 2
        };
        let answers = side_by_side(&items, slow_first, |done| told.push(done));
        assert_eq!(
            answers,
            items.iter().map(|item| item * 2).collect::<Vec<_>>()
        );
        assert_eq!(told, (1..=50).collect::<Vec<_>>());
        assert!(side_by_side(&[], slow_first, |_| panic!("nothing to tell")).is_empty());
    }
}
