//! The store on a temporary data folder: a date's three files written by each change and read
//! back, a change resumed or discarded after a stop at each step, the lock, the inputs and the
//! index.

mod archive;
mod commit;
mod common;
mod dates;
mod files;
mod found;
mod lock_and_files;
mod migrate;
mod reminders;
mod stopped;
