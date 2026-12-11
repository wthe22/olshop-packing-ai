//! The data folder (data/README.md): the write lock, each date's three files — `day.toml`,
//! `orders.csv` and `order-contents.toml`, the truth of the date — read and checked when it opens
//! and written whole by each change through `.partial/`, the inputs stored by content, and the
//! outputs. Every decision is taken from the files as they are on disk.

mod archive;
mod commit;
mod date;
mod dates;
mod day;
mod error;
mod files;
mod found;
mod inputs;
mod lock;
mod migrate;
mod older;
mod outputs;
mod partial;
mod summary;

pub use archive::{
    ArchivePlan, ArchiveWhat, Archived, DateSizes, NotArchivable, PdfFile, archive, date_sizes,
    holds_pdf, is_archived, outputs_removed, plan_archive,
};
pub use date::{ChangedFile, DateFiles, DateFolder, OpenedDate, open_date, view_date};
pub use dates::{date_seal, dates, newest_batch_rule};
pub use day::{
    DAY_TOML, DAY_TOML_SCHEMA, Damage, Day, LiveBatch, ORDER_CONTENTS_TOML, ORDERS_CSV,
    ORDERS_CSV_SCHEMA, Reprint, read_day_head, unseal,
};
pub use error::StoreError;
pub use files::{folder_size, sha256_of};
pub use found::{FoundOrder, find, matching, orders_of};
pub use inputs::{
    InputProblem, InputState, StoredInput, check_inputs, input_path, is_input_name, live_inputs,
    store_input,
};
pub use lock::DataLock;
pub use migrate::{StaleDate, migrate_date, migrated_schemas, stale_dates, stale_schema};
pub use older::{OlderData, OlderVersion, older_data};
pub use outputs::{MissingOutput, missing_outputs};
pub use partial::{Settled, partial_dir};
pub use summary::{DateRead, ReprintMark, Summaries};
