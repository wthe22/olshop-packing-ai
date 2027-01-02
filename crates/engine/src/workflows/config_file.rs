//! Reading `config.toml` (rules-file/config.md): the separators of item names, the accounts and the sort rules. A sort rule's
//! courier filters are checked against the couriers of `parser.toml`.

use std::ops::Range;

use serde::Deserialize;
use toml::Spanned;

use super::load::{File, position};
use super::{CONFIG_SCHEMA, Filter, GroupRule, SortRule, WorkflowsError};
use crate::accounts::{Account, check_account_name, check_shop_name};
use crate::ids::CourierCode;
use crate::label_order::{LabelOrder, SortKey};
use crate::names::NameSeparators;
use crate::rules::{Condition, Field, FilterError, SORT_RULE_SYNTAX, TextOp, parse_filter};
use crate::unknown::{UnknownKey, unknown_toml_keys};

#[derive(Deserialize)]
struct RawConfig {
    schema: Spanned<String>,
    /// Checked by hand: a number too low, or a value of another kind, is told in one way.
    sort_rule_syntax: Option<Spanned<toml::Value>>,
    item_name_separators: Option<Vec<Spanned<String>>>,
    #[serde(default)]
    accounts: Vec<RawAccount>,
    #[serde(default)]
    sort_rules: Vec<RawSortRule>,
}

#[derive(Deserialize)]
struct RawAccount {
    name: Spanned<String>,
    #[serde(default)]
    shops: Vec<Spanned<String>>,
}

#[derive(Deserialize)]
struct RawSortRule {
    name: Spanned<String>,
    #[serde(default = "on")]
    enabled: bool,
    order_by: Option<RawOrder>,
    groups: Vec<RawGroup>,
}

/// A label order as written: `["total_quantity desc", "name asc"]`.
type RawOrder = Spanned<Vec<Spanned<String>>>;

fn on() -> bool {
    true
}

#[derive(Deserialize)]
struct RawGroup {
    code: Spanned<String>,
    name: Spanned<String>,
    filter: Option<Spanned<String>>,
    order_by: Option<RawOrder>,
}

/// What `config.toml` holds, every check passed.
pub(super) struct Config {
    pub(super) item_name_separators: NameSeparators,
    pub(super) accounts: Vec<Account>,
    pub(super) sort_rules: Vec<SortRule>,
}

/// The keys of `config.toml` this version does not read.
pub(super) fn unknown_keys(text: &str) -> Vec<UnknownKey> {
    unknown_toml_keys::<RawConfig>(text)
}

pub(super) fn read(file: &File, codes: &[&CourierCode]) -> Result<Config, WorkflowsError> {
    let raw: RawConfig = file.parse()?;
    file.check_schema(&raw.schema, CONFIG_SCHEMA, None)?;
    file.check_syntax(&raw)?;
    Ok(Config {
        item_name_separators: file.separators(raw.item_name_separators.as_deref())?,
        accounts: file.accounts(&raw.accounts)?,
        sort_rules: file.sort_rules(&raw.sort_rules, codes)?,
    })
}

impl File<'_> {
    /// The filters and the label orders are written as this copy reads them.
    fn check_syntax(&self, raw: &RawConfig) -> Result<(), WorkflowsError> {
        let Some(syntax) = &raw.sort_rule_syntax else {
            return Err(self.error(
                &raw.schema.span(),
                format!(
                    "The line sort_rule_syntax = {SORT_RULE_SYNTAX} is missing. Add it under schema."
                ),
            ));
        };
        match syntax.get_ref().as_integer() {
            Some(SORT_RULE_SYNTAX) => Ok(()),
            Some(newer) if newer > SORT_RULE_SYNTAX => Err(self.newer()),
            _ => Err(self.error(
                &syntax.span(),
                format!("sort_rule_syntax must be {SORT_RULE_SYNTAX}."),
            )),
        }
    }

    /// The separators as written, the default for none written.
    fn separators(
        &self,
        raw: Option<&[Spanned<String>]>,
    ) -> Result<NameSeparators, WorkflowsError> {
        let Some(raw) = raw else {
            return Ok(NameSeparators::default());
        };
        if let Some(blank) = raw.iter().find(|text| text.get_ref().trim().is_empty()) {
            return Err(self.error(
                &blank.span(),
                "item_name_separators: a separator is empty or only spaces".to_string(),
            ));
        }
        let texts = raw.iter().map(|text| text.get_ref().clone()).collect();
        Ok(NameSeparators::new(texts).expect("none is blank"))
    }

    fn accounts(&self, raw: &[RawAccount]) -> Result<Vec<Account>, WorkflowsError> {
        let mut accounts: Vec<Account> = Vec::new();
        for entry in raw {
            let name = entry.name.get_ref();
            check_account_name(name, &accounts, None).map_err(|error| {
                self.error(&entry.name.span(), format!("account {name:?}: {error}"))
            })?;
            let mut account = Account {
                name: name.clone(),
                shops: Vec::new(),
            };
            for shop in &entry.shops {
                let mut known = accounts.clone();
                known.push(account.clone());
                check_shop_name(shop.get_ref(), &known).map_err(|error| {
                    self.error(
                        &shop.span(),
                        format!("shop {:?} of account {name:?}: {error}", shop.get_ref()),
                    )
                })?;
                account.shops.push(shop.get_ref().trim().to_string());
            }
            accounts.push(account);
        }
        Ok(accounts)
    }

    fn sort_rules(
        &self,
        raw: &[RawSortRule],
        codes: &[&CourierCode],
    ) -> Result<Vec<SortRule>, WorkflowsError> {
        if raw.is_empty() {
            return Ok(vec![SortRule::built_in()]);
        }
        let mut rules: Vec<SortRule> = Vec::new();
        for entry in raw {
            let name = entry.name.get_ref();
            if name.trim().is_empty() {
                return Err(self.error(&entry.name.span(), "A sort rule has no name.".to_string()));
            }
            if rules.iter().any(|rule| &rule.name == name) {
                return Err(self.error(
                    &entry.name.span(),
                    format!("Two sort rules are named {name}."),
                ));
            }
            if entry.groups.is_empty() {
                return Err(self.error(
                    &entry.name.span(),
                    format!("The sort rule {name} has no group."),
                ));
            }
            let mut groups = Vec::new();
            for (index, group) in entry.groups.iter().enumerate() {
                let last = index + 1 == entry.groups.len();
                groups.push(self.group(group, &groups, last, codes)?);
            }
            let Some(order_by) = &entry.order_by else {
                return Err(self.error(
                    &entry.name.span(),
                    format!("The sort rule {name} has no order_by line."),
                ));
            };
            rules.push(SortRule {
                name: name.clone(),
                enabled: entry.enabled,
                label_order: self.label_order(order_by)?,
                groups,
            });
        }
        if !rules.iter().any(|rule| rule.enabled) {
            return Err(self.error(
                &raw[0].name.span(),
                "Every sort rule is disabled, but a new batch needs an enabled one.".to_string(),
            ));
        }
        Ok(rules)
    }

    fn group(
        &self,
        raw: &RawGroup,
        before: &[GroupRule],
        last: bool,
        codes: &[&CourierCode],
    ) -> Result<GroupRule, WorkflowsError> {
        let code = raw.code.get_ref();
        let name = raw.name.get_ref();
        if code.trim().is_empty() {
            return Err(self.error(
                &raw.code.span(),
                format!("Group {name} has no code. Type 1 to 3 letters or digits."),
            ));
        }
        let chars = code.chars().count();
        if !(1..=3).contains(&chars) || !code.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(self.error(
                &raw.code.span(),
                format!("The group code {code:?} must be 1 to 3 letters or digits."),
            ));
        }
        if before
            .iter()
            .any(|group| group.code.eq_ignore_ascii_case(code))
        {
            return Err(self.error(
                &raw.code.span(),
                format!("Two groups have the code {code}."),
            ));
        }
        if name.trim().is_empty() {
            return Err(self.error(&raw.name.span(), format!("Group {code} has no name.")));
        }
        if before
            .iter()
            .any(|group| group.name.eq_ignore_ascii_case(name))
        {
            return Err(self.error(&raw.name.span(), format!("Two groups are named {name}.")));
        }
        let filter = match &raw.filter {
            Some(filter) => Some(self.filter(code, filter, codes)?),
            None if last => None,
            None => {
                return Err(self.error(
                    &raw.code.span(),
                    format!("Group {code} has no filter, but only the last group can have none."),
                ));
            }
        };
        let label_order = match &raw.order_by {
            Some(raw) => Some(self.label_order(raw)?),
            None => None,
        };
        Ok(GroupRule {
            code: code.clone(),
            name: name.clone(),
            filter,
            label_order,
        })
    }

    /// A label order, its error at the text it names, or at the list.
    fn label_order(&self, raw: &RawOrder) -> Result<LabelOrder, WorkflowsError> {
        let texts = raw.get_ref();
        for text in texts {
            text.get_ref()
                .parse::<SortKey>()
                .map_err(|error| self.error(&text.span(), format!("order_by: {error}")))?;
        }
        LabelOrder::parse(
            texts
                .iter()
                .map(Spanned::get_ref)
                .collect::<Vec<_>>()
                .as_slice(),
        )
        .map_err(|error| self.error(&raw.span(), format!("order_by: {error}")))
    }

    /// The filter of the group with code `group`, which its error names.
    fn filter(
        &self,
        group: &str,
        raw: &Spanned<String>,
        codes: &[&CourierCode],
    ) -> Result<Filter, WorkflowsError> {
        let text = raw.get_ref();
        let start = content_start(self.text, raw.span());
        if text.trim().is_empty() {
            return Err(self.error_at(start, format!("Group {group} has no condition.")));
        }
        let condition =
            parse_filter(text).map_err(|error| self.filter_error(group, raw.span(), error))?;
        let unknown = couriers_compared(&condition).into_iter().find(|value| {
            !codes
                .iter()
                .any(|code| code.as_str().eq_ignore_ascii_case(value))
        });
        if let Some(value) = unknown {
            return Err(self.error_at(
                start,
                format!("Group {group}: No courier has the ID {value:?}."),
            ));
        }
        Ok(Filter {
            text: text.clone(),
            condition,
        })
    }

    /// The mistake of a filter, written at `filter` of the group with code `group`, at its place in
    /// the file.
    pub(super) fn filter_error(
        &self,
        group: &str,
        filter: Range<usize>,
        error: FilterError,
    ) -> WorkflowsError {
        let (line, col) = error.at.unwrap_or((1, 1));
        let (base_line, base_col) = position(self.text, content_start(self.text, filter));
        let (line, col) = if line == 1 {
            (base_line, base_col + col - 1)
        } else {
            (base_line + line - 1, col)
        };
        WorkflowsError {
            file: self.name,
            line,
            col,
            message: format!("Group {group}: {}", error.message),
        }
    }
}

/// The values of the condition's `courier ==` and `courier !=`, each a courier's code; `""`, no
/// courier, is not one of them.
pub(super) fn couriers_compared(condition: &Condition) -> Vec<&str> {
    match condition {
        Condition::Text {
            field: Field::Courier,
            op: TextOp::Equal | TextOp::NotEqual,
            value,
        } if !value.is_empty() => vec![value.as_str()],
        Condition::Not(inner) => couriers_compared(inner),
        Condition::And(all) | Condition::Or(all) => {
            all.iter().flat_map(couriers_compared).collect()
        }
        _ => Vec::new(),
    }
}

/// Where a string's content starts: after its opening quote, or after `'''` and the line break
/// a multi-line string may open with.
fn content_start(text: &str, span: Range<usize>) -> usize {
    let token = &text[span.clone()];
    if token.starts_with("'''") || token.starts_with("\"\"\"") {
        let after = span.start + 3;
        match &text[after..] {
            rest if rest.starts_with("\r\n") => after + 2,
            rest if rest.starts_with('\n') => after + 1,
            _ => after,
        }
    } else {
        span.start + 1
    }
}
