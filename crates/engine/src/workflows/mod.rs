//! The two files of the data folder (rules-file/README.md): `parser.toml`, the couriers, the clues
//! that name them and the images that are not couriers, and `config.toml`, the accounts, the sort
//! rules and the days after which old output PDFs are deleted. Both are the owner's; a bundled copy
//! is written when one is missing.

mod accounts;
mod cleanup;
mod config_file;
mod couriers;
mod edit;
mod gap;
mod lists;
mod load;
mod order_ids;
mod parser_file;
mod remember;

use std::fmt;

use regex::Regex;

use crate::accounts::Account;
use crate::ids::CourierCode;
use crate::label::{Caption, Form};
use crate::label_order::LabelOrder;
use crate::record::{LabelGroupRule, LabelSortRule};
use crate::rules::Condition;

pub use self::accounts::write_accounts;
pub use self::cleanup::write_delete_output_pdfs_after_days;
pub use self::couriers::{
    CourierEdit, CourierError, add_courier, change_courier, delete_courier, forget_logos,
    rule_picking,
};
pub use self::edit::{
    EditError, GroupEdit, NewRule, RuleEdit, add_rule, delete_rule, rename_rule,
    rules_without_order, set_rule_enabled, write_legacy_orders, write_rule,
};
pub use self::gap::{INSTANT_PART, ParserGap, parser_gap};
pub use self::lists::{CaptionedEdit, ListEdit, ListError, write_list};
pub use self::load::{load_workflows, of_a_newer_version, unknown_rules_keys};
pub use self::order_ids::{FormError, add_order_id_form};
pub use self::remember::{LogoIs, forget_not_couriers, remember_logo};

pub const PARSER_FILE: &str = "parser.toml";
pub const CONFIG_FILE: &str = "config.toml";

/// The parser the program carries: its couriers, the channel strips that are not couriers, the
/// Order ID forms, the ship-by captions and the packing-list text.
pub const BUNDLED_PARSER: &str = include_str!("../../parser.toml");
/// The config the program carries: no account and no sort rule.
pub const BUNDLED_CONFIG: &str = include_str!("../../config.toml");

/// The name of the rule a config without any sort rule stands in with.
pub const BUILT_IN_RULE: &str = "default";

/// The bundled files, loaded.
pub fn load_bundled() -> Workflows {
    load_workflows(BUNDLED_PARSER, BUNDLED_CONFIG).expect("the bundled files load")
}

#[derive(Clone, Debug)]
pub struct Workflows {
    pub couriers: Vec<Courier>,
    pub classifiers: Vec<Classifier>,
    /// Header images answered *Not a courier*, by their byte hash.
    pub not_courier_logos: Vec<String>,
    /// The Order ID's forms: a token one matches fully, anywhere on the page.
    pub order_id_forms: Vec<IdForm>,
    /// Order ID forms read only right after their caption, when no token fits `order_id_forms`.
    pub order_id_captioned: Vec<CaptionedForm>,
    /// The captions the ship-by date is printed after.
    pub ship_by_captions: Vec<Caption>,
    /// Text that marks a page as the shop's packing list.
    pub packing_list_text: Vec<String>,
    /// The output PDFs of the dates older than this many days (at least 1) are deleted at each
    /// start; none: never.
    pub delete_output_pdfs_after_days: Option<u16>,
    /// In the order they were made.
    pub accounts: Vec<Account>,
    pub sort_rules: Vec<SortRule>,
}

impl Workflows {
    pub fn courier(&self, code: &CourierCode) -> Option<&Courier> {
        self.couriers.iter().find(|courier| &courier.code == code)
    }

    pub fn sort_rule(&self, name: &str) -> Option<&SortRule> {
        self.sort_rules.iter().find(|rule| rule.name == name)
    }

    /// Whether the rules already know a header image by its byte hash: a courier's logo or an
    /// image answered *Not a courier*. Only an image they do not know needs its appearance read.
    pub fn knows_logo(&self, hash: &str) -> bool {
        self.not_courier_logos.iter().any(|known| known == hash)
            || self
                .classifiers
                .iter()
                .any(|classifier| classifier.logos.iter().any(|known| known == hash))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Courier {
    pub code: CourierCode,
    pub name: String,
}

/// The name of the courier with `code`, or the code when the rules no longer name it.
pub fn courier_name<'a>(couriers: &'a [Courier], code: &'a str) -> &'a str {
    couriers
        .iter()
        .find(|courier| courier.code.as_str() == code)
        .map_or(code, |courier| courier.name.as_str())
}

/// The clues that name one courier (courier.md).
#[derive(Clone, Debug)]
pub struct Classifier {
    pub courier: CourierCode,
    /// XXH3-64 of a logo's encoded bytes.
    pub logos: Vec<String>,
    /// XXH3-64 of a masked logo's 64 × 64 appearance.
    pub shapes: Vec<String>,
    pub tracking_id: Option<IdForm>,
    /// The caption the tracking ID is printed after: the ID is read only there, and the caption
    /// names the courier.
    pub tracking_caption: Option<Caption>,
    /// Printed text that stands in for the logo where no header image can be read, and picks one
    /// courier of those that share a caption.
    pub text: Vec<String>,
}

/// An ID form read only right after the caption the label prints.
#[derive(Clone, Debug)]
pub struct CaptionedForm {
    pub caption: Caption,
    pub form: IdForm,
}

/// A tracking-ID or Order ID form: a token must match it fully.
#[derive(Clone, Debug)]
pub struct IdForm {
    pub source: String,
    pub full: Regex,
    /// For the whitespace-collapsed text of a spaced-out page.
    pub unanchored: Regex,
}

impl IdForm {
    pub fn matches(&self, token: &str) -> bool {
        self.full.is_match(token)
    }

    pub fn form(&self) -> Form<'_> {
        Form {
            source: &self.source,
            full: &self.full,
            unanchored: &self.unanchored,
        }
    }
}

/// A named list of label group rules; a batch is sorted by one.
#[derive(Clone, Debug)]
pub struct SortRule {
    pub name: String,
    /// Offered on New batch. A rule that is off is kept, and an amend still reads with it.
    pub enabled: bool,
    /// The order of the labels of a group without one of its own; the legacy order for a rule the
    /// file holds none for.
    pub label_order: LabelOrder,
    pub groups: Vec<GroupRule>,
}

impl SortRule {
    /// The rule a file without any stands in with: `default`, one group `Z Lainnya` that takes
    /// every order.
    pub fn built_in() -> SortRule {
        SortRule {
            name: BUILT_IN_RULE.to_string(),
            enabled: true,
            label_order: LabelOrder::read(),
            groups: vec![GroupRule {
                code: "Z".to_string(),
                name: "Lainnya".to_string(),
                filter: None,
                label_order: None,
            }],
        }
    }

    /// The rule as a saved batch keeps it.
    pub fn snapshot(&self) -> LabelSortRule {
        LabelSortRule {
            name: self.name.clone(),
            label_order: Some(self.label_order.clone()),
            label_groups: self
                .groups
                .iter()
                .map(|group| LabelGroupRule {
                    code: group.code.clone(),
                    name: group.name.clone(),
                    filter: group.filter.as_ref().map(|filter| filter.text.clone()),
                    label_order: group.label_order.clone(),
                })
                .collect(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct GroupRule {
    pub code: String,
    pub name: String,
    /// None: takes every order left; only the last group.
    pub filter: Option<Filter>,
    /// None: the rule's.
    pub label_order: Option<LabelOrder>,
}

/// A filter as written and as parsed.
#[derive(Clone, Debug)]
pub struct Filter {
    pub text: String,
    pub condition: Condition,
}

/// A check of `parser.toml` or `config.toml` that failed, at its line and column in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowsError {
    pub file: &'static str,
    pub line: usize,
    pub col: usize,
    pub message: String,
}

impl fmt::Display for WorkflowsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}, line {}, col {}: {}",
            self.file, self.line, self.col, self.message
        )
    }
}

impl std::error::Error for WorkflowsError {}

#[cfg(test)]
mod tests;
