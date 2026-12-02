//! The store on a temporary data folder: a date's three files written by each change and read
//! back, `.partial/` settled after a stop, the lock, the inputs and the index.

mod archive;
mod commit;
mod common;
mod dates;
mod files;
mod found;
mod lock_and_files;
mod migrate;
