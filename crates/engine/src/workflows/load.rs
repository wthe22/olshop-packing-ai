//! Reading `parser.toml` and `config.toml` and every check of the design, each naming its file,
//! line and column.

use std::ops::Range;

use serde::de::DeserializeOwned;
use toml::Spanned;

use super::{CONFIG_SCHEMA, PARSER_SCHEMA, Workflows, WorkflowsError, config_file, parser_file};
use crate::record::SCHEMA;
use crate::schema::{Schema, SchemaFit};
use crate::unknown::UnknownKey;

/// One file's text and name, for the errors its checks raise.
pub(super) struct File<'a> {
    pub(super) name: &'static str,
    pub(super) text: &'a str,
}

impl File<'_> {
    pub(super) fn error(&self, span: &Range<usize>, message: String) -> WorkflowsError {
        self.error_at(span.start, message)
    }

    pub(super) fn error_at(&self, offset: usize, message: String) -> WorkflowsError {
        let (line, col) = position(self.text, offset);
        WorkflowsError {
            file: self.name,
            line,
            col,
            message,
        }
    }

    /// The text as TOML of the shape `T`.
    pub(super) fn parse<T: DeserializeOwned>(&self) -> Result<T, WorkflowsError> {
        toml::from_str(self.text).map_err(|error| {
            let at = error.span().map_or(0, |span| span.start);
            self.error_at(at, error.message().to_string())
        })
    }

    /// Every version of the major this copy writes (`expected`) reads: a key it does not know is
    /// passed over. `older`: what the owner does with a file of an older major.
    pub(super) fn check_schema(
        &self,
        schema: &Spanned<String>,
        expected: Schema,
        older: Option<&str>,
    ) -> Result<(), WorkflowsError> {
        let found = schema.get_ref();
        let message = match Schema::parse(found).map(|version| expected.fit(version)) {
            Some(SchemaFit::Reads) => return Ok(()),
            Some(SchemaFit::Newer) => return Err(self.newer()),
            Some(SchemaFit::Older) => format!(
                "format {found} is too old: this version of the app reads {}{}",
                expected.family(),
                older.map(|what| format!(". {what}")).unwrap_or_default()
            ),
            None => format!("schema {found:?} is not a version number (such as {expected})"),
        };
        Err(self.error(&schema.span(), message))
    }

    /// The file is of a format, or of a syntax of its sort rules, above this copy's.
    pub(super) fn newer(&self) -> WorkflowsError {
        WorkflowsError {
            file: self.name,
            line: 0,
            col: 0,
            message: saved_by_a_newer_version(self.name),
        }
    }
}

/// Why `file`, of a format above this copy's, is not opened.
pub fn saved_by_a_newer_version(file: &str) -> String {
    format!("{file} was saved by a newer version of the app. Update the app to open it.")
}

/// Read the two files' texts; the first failing check is the error.
pub fn load_workflows(parser: &str, config: &str) -> Result<Workflows, WorkflowsError> {
    let parser = parser_file::read(&File {
        name: super::PARSER_FILE,
        text: parser,
    })?;
    let codes: Vec<_> = parser
        .couriers
        .iter()
        .map(|courier| &courier.code)
        .collect();
    let config = config_file::read(
        &File {
            name: super::CONFIG_FILE,
            text: config,
        },
        &codes,
    )?;
    Ok(Workflows {
        couriers: parser.couriers,
        profiles: parser.profiles,
        not_courier_logos: parser.not_courier_logos,
        order_ids: parser.order_ids,
        ship_by: parser.ship_by,
        packing_list_text: parser.packing_list_text,
        item_name_separators: config.item_name_separators,
        accounts: config.accounts,
        sort_rules: config.sort_rules,
    })
}

/// The rules the two texts hold, one of them as an edit makes it. A check it fails is told without its
/// line: that text is written nowhere, so no file has the line.
pub(super) fn load_edited(parser: &str, config: &str) -> Result<Workflows, WorkflowsError> {
    load_workflows(parser, config).map_err(|error| WorkflowsError {
        line: 0,
        col: 0,
        ..error
    })
}

/// The keys of the two files this version does not read, each with its file: they are kept, and
/// named for the owner to look at. A file of a newer version than this copy writes is expected to
/// hold keys it does not know and names none.
pub fn unknown_rules_keys(parser: &str, config: &str) -> Vec<(&'static str, UnknownKey)> {
    let named = |name: &'static str, text: &str, writes, keys: fn(&str) -> Vec<UnknownKey>| {
        let keys = if newer_than(text, writes) {
            Vec::new()
        } else {
            keys(text)
        };
        keys.into_iter().map(move |key| (name, key))
    };
    named(
        super::PARSER_FILE,
        parser,
        PARSER_SCHEMA,
        parser_file::unknown_keys,
    )
    .chain(named(
        super::CONFIG_FILE,
        config,
        CONFIG_SCHEMA,
        config_file::unknown_keys,
    ))
    .collect()
}

/// Whether a TOML text names a `schema` newer than this copy writes in `packing-app.toml`.
pub fn of_a_newer_version(text: &str) -> bool {
    newer_than(text, SCHEMA)
}

pub(super) fn newer_than(text: &str, writes: Schema) -> bool {
    #[derive(serde::Deserialize)]
    struct Version {
        schema: String,
    }
    toml::from_str::<Version>(text)
        .ok()
        .and_then(|found| Schema::parse(&found.schema))
        .is_some_and(|found| found > writes)
}

/// The 1-based line and column of a byte offset.
pub(super) fn position(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset.min(text.len())];
    let line = before.matches('\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |at| at + 1);
    (line, before[line_start..].chars().count() + 1)
}
