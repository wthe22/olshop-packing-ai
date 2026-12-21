//! What a courier and an item are called where they are shown, filtered or sorted by: a courier by
//! its name in `parser.toml`, an item by its name up to the first separator of `config.toml`
//! (rules-file/config.md, Item names).

use crate::orders::shown_variation;
use crate::workflows::Courier;

/// The texts an item's name is cut at, each matched exactly as written, its spaces included; none:
/// names are shown whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameSeparators(Vec<String>);

/// What a `config.toml` without the key cuts at.
impl Default for NameSeparators {
    fn default() -> Self {
        NameSeparators(vec![" | ".to_string()])
    }
}

impl NameSeparators {
    /// None when one of them is empty or only spaces: it would cut a name at any word.
    pub fn new(texts: Vec<String>) -> Option<Self> {
        let blank = texts.iter().any(|text| text.trim().is_empty());
        (!blank).then_some(NameSeparators(texts))
    }

    pub fn texts(&self) -> &[String] {
        &self.0
    }

    /// An item's name as a summary shows it: up to the separator that comes first in it.
    pub fn short_name<'n>(&self, name: &'n str) -> &'n str {
        let cut = (self.0.iter())
            .filter_map(|separator| name.find(separator.as_str()))
            .min()
            .unwrap_or(name.len());
        name[..cut].trim()
    }

    /// The `display_name` of a filter and a label order: the short name plus the variation after an
    /// em dash; `Default` is no variation.
    pub fn display_name(&self, name: &str, variation: &str) -> String {
        let short = self.short_name(name);
        match shown_variation(variation) {
            "" => short.to_string(),
            variant => format!("{short} — {variant}"),
        }
    }
}

/// What the rules give names by, for a filter, a label order and a summary.
#[derive(Clone, Copy)]
pub struct Names<'a> {
    /// The couriers of `parser.toml`, which name the records' courier codes.
    pub couriers: &'a [Courier],
    /// The separators of `config.toml`.
    pub separators: &'a NameSeparators,
}
