//! A date's files before 4.0 (`day.toml` 3.x, `orders.csv`, `order-contents.toml`), read only by
//! the migration.

mod contents_toml;
mod day_toml;
mod orders_csv;
mod read;

pub use day_toml::DAY_TOML_SCHEMA as V3_DAY_TOML_SCHEMA;
pub use read::read_v3;
