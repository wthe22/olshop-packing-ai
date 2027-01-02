//! The two files of the data folder (rules-file/README.md): `parser.toml`, the couriers, the label
//! profiles that name them, the images that are not couriers and the rules that read a label's
//! fields, and `config.toml`, the accounts, the sort rules and the separators of item names. Both are the owner's; a bundled copy
//! is written when one is missing. Beside them `app.toml` ([`AppToml`]) holds what the app itself
//! keeps about the data.

mod accounts;
mod app_toml;
mod config_file;
mod config_older;
mod couriers;
mod edit;
mod inline;
mod item_names;
mod lists;
mod load;
mod logos;
mod order_ids;
mod parser_file;
mod parser_older;
mod parser_render;
mod profiles;
mod remember;

use std::fmt;

use regex::Regex;

use crate::accounts::Account;
use crate::ids::CourierCode;
use crate::label::{Caption, Form, OrderIdRule, ShipBy};
use crate::label_order::LabelOrder;
use crate::names::{NameSeparators, Names};
use crate::record::{LabelGroupRule, LabelSortRule};
use crate::rules::Condition;
use crate::schema::Schema;

pub use self::accounts::write_accounts;
pub use self::app_toml::{
    APP_TOML, APP_TOML_SCHEMA, AppToml, newer_app_toml, unknown_app_toml_keys,
};
pub use self::config_older::{
    MigratedConfig, convert_config, migrate_config, older_config, older_delete_days,
};
pub use self::couriers::{
    CourierError, DEFAULT_PROFILE, NewCourier, add_courier, delete_courier, rename_courier,
    rule_picking,
};
pub use self::edit::{
    EditError, GroupEdit, NewRule, RuleEdit, add_rule, delete_rule, rename_rule, rule_gone,
    set_rule_enabled, write_rule,
};
pub use self::item_names::{SeparatorsError, write_separators};
pub use self::lists::{IdRuleEdit, ListEdit, ListError, ShipByEdit, write_list};
pub use self::load::{
    load_workflows, of_a_newer_version, saved_by_a_newer_version, unknown_rules_keys,
};
pub use self::logos::{LogoEdit, LogoFault};
pub use self::order_ids::{FormError, add_order_id_form};
pub use self::parser_older::{convert_parser, migrate_parser, older_parser};
pub use self::profiles::{
    ProfileEdit, ProfileError, TrackingEdit, add_profile, change_profile, delete_profile,
    enable_profile, set_tracking_form, tracking_form_profile,
};
pub use self::remember::{LogoIs, move_logo, remember_logo};

pub const PARSER_FILE: &str = "parser.toml";
pub const CONFIG_FILE: &str = "config.toml";

/// The schema of `parser.toml`: 2.0 since v0.10.0-alpha.16, which reshaped it into label profiles
/// and ordered lists. A 1.x file is converted in memory ([`convert_parser`]) and written only by
/// the owner's migration at start ([`migrate_parser`]).
pub const PARSER_SCHEMA: Schema = Schema::new(2, 0);

/// The schema of `config.toml`: 3.0 since v0.13.0-alpha.14, which says how its sort rules are written
/// (`sort_rule_syntax`). A change of that syntax alone raises only its own number. A 1.x or 2.x file is
/// converted in memory ([`convert_config`]) and written only by the owner's migration at start
/// ([`migrate_config`]).
pub const CONFIG_SCHEMA: Schema = Schema::new(3, 0);

/// The parser the program carries: its couriers and their label profiles, the channel strips that
/// are not couriers, the Order ID rules, the ship-by rules and the packing-list headings.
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
    /// Every label profile, on or off, in file order; a reader takes only those that are on
    /// ([`Workflows::profiles_on`]).
    pub profiles: Vec<Profile>,
    /// Header images answered *Not a courier*.
    pub not_courier_logos: Vec<Logo>,
    /// How the Order ID is read, tried in file order; the first that finds one gives it.
    pub order_ids: Vec<IdRule>,
    /// The captions the ship-by date is printed after, each with the date's format, in file order.
    pub ship_by: Vec<ShipBy>,
    /// The headings that mark a page as the shop's packing list.
    pub packing_list_text: Vec<String>,
    /// What an item's name is cut at where it is shown.
    pub item_name_separators: NameSeparators,
    /// In the order they were made.
    pub accounts: Vec<Account>,
    pub sort_rules: Vec<SortRule>,
}

impl Workflows {
    pub fn courier(&self, code: &CourierCode) -> Option<&Courier> {
        self.couriers.iter().find(|courier| &courier.code == code)
    }

    /// The profiles a label is read with: those that are on, as if the others were not written.
    pub fn profiles_on(&self) -> impl Iterator<Item = &Profile> {
        self.profiles.iter().filter(|profile| profile.enabled)
    }

    /// The profile of the courier with this name.
    pub fn profile(&self, courier: &CourierCode, name: &str) -> Option<&Profile> {
        (self.profiles.iter()).find(|profile| &profile.courier == courier && profile.name == name)
    }

    /// The Order ID rules as the reader takes them, in file order.
    pub fn order_id_rules(&self) -> Vec<OrderIdRule<'_>> {
        (self.order_ids.iter())
            .map(|rule| OrderIdRule {
                caption: rule.caption.as_ref(),
                form: rule.form.form(),
            })
            .collect()
    }

    /// What the couriers and the items are called.
    pub fn names(&self) -> Names<'_> {
        Names {
            couriers: &self.couriers,
            separators: &self.item_name_separators,
        }
    }

    pub fn sort_rule(&self, name: &str) -> Option<&SortRule> {
        self.sort_rules.iter().find(|rule| rule.name == name)
    }

    /// Whether the rules know a header image by a hash of it, of its bytes or of its appearance: a
    /// logo of a profile that is on, or an image answered *Not a courier*.
    pub fn knows_logo(&self, hash: &str) -> bool {
        let held = |logos: &[Logo]| logos.iter().any(|logo| logo.hash == hash);
        held(&self.not_courier_logos) || self.profiles_on().any(|profile| held(&profile.logos))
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

/// One label layout of a courier and the clues that name it (courier.md): its logos, how its
/// tracking ID is read and its keywords. Several profiles may name one courier.
#[derive(Clone, Debug)]
pub struct Profile {
    /// Unique among its courier's profiles.
    pub name: String,
    pub courier: CourierCode,
    /// Its header images, each by a hash of its bytes or of its appearance.
    pub logos: Vec<Logo>,
    /// How its tracking ID is read, tried in file order. A rule with a caption is read only right
    /// after it, and the caption names the profile.
    pub tracking_ids: Vec<IdRule>,
    /// Words that stand in for the logo where no header image can be read, and pick one profile of
    /// those that share a caption: each found whole, as written, in the page's label part.
    pub keywords: Vec<String>,
    /// Off: read as if it were not written.
    pub enabled: bool,
}

impl Profile {
    /// The first of its tracking rules with `caption` (none: read anywhere) that `id` fits.
    pub fn fitting(&self, id: &str, caption: Option<&Caption>) -> Option<&IdRule> {
        let words = caption.map(|caption| caption.words.as_str());
        self.tracking_ids.iter().find(|rule| {
            rule.caption.as_ref().map(|own| own.words.as_str()) == words && rule.form.matches(id)
        })
    }

    /// Whether any of its tracking rules, with a caption or not, fits `id`.
    pub fn fits_any(&self, id: &str) -> bool {
        self.tracking_ids.iter().any(|rule| rule.form.matches(id))
    }
}

/// A header image, by the XXH3-64 of its encoded bytes or of its 64 × 64 appearance (a masked logo,
/// whose bytes name nothing), with the owner's words about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Logo {
    pub hash: String,
    pub description: String,
}

/// How an ID is read: a token its form fits fully, anywhere on the label part; or, with a caption,
/// the ID right after it.
#[derive(Clone, Debug)]
pub struct IdRule {
    pub caption: Option<Caption>,
    pub form: IdForm,
    pub description: String,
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
            full: &self.full,
            unanchored: &self.unanchored,
        }
    }
}

/// A named list of label group rules; a batch is sorted by one.
#[derive(Clone, Debug)]
pub struct SortRule {
    pub name: String,
    /// In the Sort screen's list of rules. A rule that is off is kept, and an amend still reads with it.
    pub enabled: bool,
    /// The order of the labels of a group without one of its own.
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

/// A check of `parser.toml`, `config.toml` or `app.toml` that failed, at its line and column in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowsError {
    pub file: &'static str,
    /// From 1, as `col`; 0: no line of the file has it, and the message stands alone.
    pub line: usize,
    pub col: usize,
    pub message: String,
}

impl fmt::Display for WorkflowsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            return f.write_str(&self.message);
        }
        write!(
            f,
            "{}, line {}, column {}: {}",
            self.file, self.line, self.col, self.message
        )
    }
}

impl std::error::Error for WorkflowsError {}

#[cfg(test)]
mod tests;
