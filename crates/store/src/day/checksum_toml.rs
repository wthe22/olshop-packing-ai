//! `checksum.toml`: the SHA-256 of `label-pages.csv`, `order-contents.csv` and `problems.toml` as the
//! app last wrote them, so one changed outside the app is named when the date opens.

use std::collections::BTreeMap;

use packing_engine::schema::Schema;
use serde::{Deserialize, Serialize};

use crate::files::sha256_of_bytes;

pub const CHECKSUM_TOML_SCHEMA: Schema = Schema::new(1, 0);

#[derive(Serialize, Deserialize)]
struct Root {
    schema: String,
    sha256: BTreeMap<String, String>,
}

/// The file naming the SHA-256 of each of `files`, by name.
pub(super) fn text_of(files: &[(&str, &String)]) -> String {
    let root = Root {
        schema: CHECKSUM_TOML_SCHEMA.to_string(),
        sha256: (files.iter())
            .map(|(name, text)| {
                let sha = sha256_of_bytes(text.as_bytes());
                (name.to_string(), sha.as_str().to_string())
            })
            .collect(),
    };
    toml::to_string(&root).expect("plain TOML")
}

/// The SHA-256 the file names for each file; none when it does not read.
pub(crate) fn named(text: &str) -> Option<BTreeMap<String, String>> {
    toml::from_str::<Root>(text).ok().map(|root| root.sha256)
}
