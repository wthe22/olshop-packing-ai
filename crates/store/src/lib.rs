//! The data folder (data/README.md): the write lock, each date's three files — `day.toml`,
//! `orders.csv` and `order-contents.toml`, the truth of the date — read and checked when it opens
//! and written whole by each change through its working folder, the inputs stored by content, and
//! the outputs. Every decision is taken from the files as they are on disk.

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
mod summary;
mod working;

pub use archive::{
    ArchivePlan, ArchiveWhat, Archived, DateLook, DateSizes, NotArchivable, PdfFile, archive,
    holds_pdf, is_archived, look_at_date, plan_archive,
};
pub use date::{ChangedFile, DateFiles, DateFolder, OpenedDate, open_date};
pub use dates::{date_seal, dates, newest_batch_rule};
pub use day::{
    DAY_TOML, DAY_TOML_SCHEMA, Damage, Day, LiveBatch, ORDER_CONTENTS_TOML, ORDERS_CSV,
    ORDERS_CSV_SCHEMA, Reprint, read_day_head, unseal,
};
pub use error::StoreError;
pub use files::{folder_size, sha256_of};
pub use found::{FoundOrder, find, matching, orders_of};
pub use inputs::{
    InputProblem, InputState, check_inputs, copy_in, input_name, input_path, is_input_name,
    is_known_input, live_inputs,
};
pub use lock::DataLock;
pub use migrate::{StaleDate, migrate_date, migrated_schemas, stale_dates, stale_schema};
pub use older::{OlderData, OlderVersion, older_data};
pub use outputs::{MissingOutput, missing_outputs};
pub use summary::{DateRead, ReprintMark, Summaries};
pub use working::{
    CannotDiscard, CannotResume, Check, CheckedAccount, CheckedOrder, Code, CopyIn, Finished,
    MakePdf, OPERATION_TOML, Operation, OperationKind, PROGRESS_TXT, PdfSource, REPLACED, Records,
    Step, Unfinished, WORKING, Work, discard_unfinished, finish_unfinished, reopen_unfinished,
    unfinished, working_dir, working_of,
};
