//! The window commands, grouped by screen: [`start`] (the data folder, *About*), [`read_only`] (**Open
//! read-only** when the data folder does not open), [`unfinished`] (the changes that did not finish,
//! asked about at start), [`migrate`] (the dates of an older schema, asked about at start), [`accounts`] (the Shops page's accounts), [`couriers`] (the couriers of the Parse rules page and the logo prompt), [`parse_rules`] (the rest of the Parse rules page), [`panel`] (the
//! dates), [`archive`] (a date's PDFs deleted, Settings › Storage), [`day`] (the Day screen, Printed, revert, restore), [`batch`] (new batch, plan, save,
//! amend), [`search`] (search and export), [`range`] (the summary of several dates), [`reminders`] (the Reminders page), [`rules`] (the Sort rules screen), [`item_names`] (Settings' separators of item names) and [`changes`] (what
//! other copies of the app wrote). `content_run` is what the Sort and Day screens share. Each command is a thin wrapper over a plain function the tests
//! call.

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
