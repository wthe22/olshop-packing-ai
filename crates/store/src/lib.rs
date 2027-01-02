//! The data folder (data/README.md): the write lock, each date's six files — `day.toml`,
//! `label-pages.csv`, `order-contents.csv`, `problems.toml`, `summary.toml` and `checksum.toml` — read and
//! checked when it opens and written by each change through its working folder, the inputs stored
//! by content, and the outputs; and `app.toml`, the reminders in it marked by the change that prints
//! their order. Every decision is taken from the files as they are on disk.

mod app_toml;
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
mod reminders;
mod summary;
mod working;

pub use app_toml::{app_toml_text, change_app_toml, read_app_toml};
pub use archive::{
    ArchivePlan, ArchiveWhat, Archived, DateLook, DateSizes, NotArchivable, PdfFile, archive,
    holds_pdf, is_archived, look_at_date, plan_archive,
};
pub use date::{ChangedFile, DATA_FILES, DateFiles, DateFolder, OpenedDate, open_date};
pub use dates::{date_seal, dates, newest_batch_rule};
pub use day::{
    BatchSummary, CHECKSUM_TOML, CHECKSUM_TOML_SCHEMA, ContentSummary, CourierCount, DAY_TOML,
    DAY_TOML_SCHEMA, Damage, Day, GroupSummary, InputSummary, LABEL_PAGES_CSV,
    LABEL_PAGES_CSV_SCHEMA, LiveBatch, Numbered, ORDER_CONTENTS_CSV, ORDER_CONTENTS_CSV_SCHEMA,
    ORDER_CONTENTS_TOML, ORDERS_CSV, PAGES_CSV, PROBLEM_TYPES, PROBLEMS_TOML, PROBLEMS_TOML_SCHEMA,
    PageCount, RECORD_FILES, SUMMARY_TOML, SUMMARY_TOML_SCHEMA, ShopSummary, SummaryToml,
    VERIFIER_TYPES, read_date_contents, read_date_summary, read_day_head, read_summary, unseal,
};
pub use error::StoreError;
pub use files::{folder_size, sha256_of, write_replacing};
pub use found::{FoundOrder, find, matching, orders_of, printed};
pub use inputs::{
    InputProblem, InputState, check_inputs, copy_in, input_name, input_path, is_input_name,
    is_known_input, live_inputs,
};
pub use lock::DataLock;
pub use migrate::{
    StaleDate, lacks_values, migrate_date, migrated_schemas, read_older, stale_dates, stale_schema,
    write_migrated,
};
pub use older::{OlderData, OlderVersion, older_data};
pub use outputs::{MissingOutput, missing_outputs};
pub use reminders::{Looked, ReminderPlace, look_for, places, settle};
pub use summary::{DateRead, Summaries};
pub use working::{
    CannotDiscard, CannotResume, Check, CheckedAccount, Code, CopyIn, Finished, MakePdf,
    OPERATION_TOML, Operation, OperationKind, PROGRESS_TXT, PdfSource, REPLACED, Records, Step,
    Unfinished, WORKING, Work, discard_unfinished, finish_unfinished, reopen_unfinished,
    unfinished, working_dir, working_of,
};
