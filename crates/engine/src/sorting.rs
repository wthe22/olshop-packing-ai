//! Steps 9 and 10 of the workflow (03-plan.md, groups.md): a batch's orders sorted into label
//! groups — each group, in order, takes the orders its filter matches from what is left; what is
//! left at the end is the rest — and inside each group by its label order into runs of one order
//! content, which give the printing order and the file names.

use std::collections::HashMap;
use std::fmt;

use crate::copies::Copy;
use crate::ids::BatchId;
use crate::label_order::{LabelOrder, SortValues, Sortable};
use crate::record::{ItemPick, OrderContent};
use crate::record::{LabelGroupRule, LabelSortRule};
use crate::rules::evaluate_filter;
use crate::workflows::{Courier, Filter, SortRule};

/// The rest group when the last group has a filter or was skipped: Windows allows no `?` in a
/// file name, so its file name has no code.
pub const REST_CODE: &str = "?";
pub const REST_NAME: &str = "Uncategorised";

/// A file name is cut at this many characters.
pub const NAME_LIMIT: usize = 100;

/// A batch's plan: its groups in the owner's order, and the label order of the groups without
/// one of their own and of the rest.
#[derive(Clone, Debug)]
pub struct Plan {
    pub groups: Vec<PlanGroup>,
    pub label_order: LabelOrder,
}

/// One group of a batch's plan: the sort rule's, or a one-off, in the order the owner left them.
#[derive(Clone, Debug)]
pub struct PlanGroup {
    pub code: String,
    pub name: String,
    /// None: takes every order left.
    pub filter: Option<Filter>,
    /// The owner's file name, without `.pdf`; none for the suggested one.
    pub file_name: Option<String>,
    /// None: the plan's.
    pub label_order: Option<LabelOrder>,
}

/// The start of the name a plan changed for one batch is saved under.
pub const CUSTOM_PREFIX: &str = "Custom";

/// The name a plan changed for `batch` is saved under: `Custom - Batch 3`.
pub fn custom_rule_name(batch: BatchId) -> String {
    format!("{CUSTOM_PREFIX} - Batch {batch}")
}

/// A name a plan changed for one batch was saved under, not a sort rule's: *Custom* then a dash,
/// with or without spaces (`Custom - Batch 3`, `custom-x`); `Custom Parts` is a sort rule's.
pub fn is_custom_rule_name(name: &str) -> bool {
    let name = name.trim().to_lowercase();
    name.strip_prefix(&CUSTOM_PREFIX.to_lowercase())
        .is_some_and(|rest| rest.trim_start().starts_with('-'))
}

/// The plan as a saved batch keeps it: the rule's name, the label order and the groups as used.
pub fn plan_snapshot(rule_name: &str, plan: &Plan) -> LabelSortRule {
    LabelSortRule {
        name: rule_name.to_string(),
        label_order: plan.label_order.clone(),
        label_groups: plan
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

/// The plan a sort rule proposes: its groups in file order and its label order.
pub fn plan_of(rule: &SortRule) -> Plan {
    Plan {
        groups: rule
            .groups
            .iter()
            .map(|group| PlanGroup {
                code: group.code.clone(),
                name: group.name.clone(),
                filter: group.filter.clone(),
                file_name: None,
                label_order: group.label_order.clone(),
            })
            .collect(),
        label_order: rule.label_order.clone(),
    }
}

/// Orders next to each other in a group PDF with the same order content, in printing order. One
/// content makes more than one run when the label order sorts by a field its orders differ in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentBlock {
    pub content: OrderContent,
    /// Copy indexes.
    pub orders: Vec<usize>,
}

/// A label group that took orders, and its group PDF.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortedGroup {
    pub code: String,
    pub name: String,
    /// The group PDF's name in the date folder, with `.pdf`.
    pub file: String,
    /// In printing order.
    pub contents: Vec<ContentBlock>,
}

impl SortedGroup {
    pub fn order_count(&self) -> usize {
        self.contents.iter().map(|block| block.orders.len()).sum()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortedBatch {
    pub batch: BatchId,
    /// The groups that took an order, in plan order; the rest last.
    pub groups: Vec<SortedGroup>,
}

impl SortedBatch {
    /// Every order as (group index, copy index), in printing order: group by group, content by
    /// content, then reading position.
    pub fn printing_order(&self) -> Vec<(usize, usize)> {
        self.groups
            .iter()
            .enumerate()
            .flat_map(|(group, sorted)| {
                sorted
                    .contents
                    .iter()
                    .flat_map(move |block| block.orders.iter().map(move |&copy| (group, copy)))
            })
            .collect()
    }

    /// `{batch} Summary.pdf`.
    pub fn summary_file(&self) -> String {
        format!("{} Summary.pdf", self.batch)
    }
}

/// An order's content: its lines as (name, variation, quantity, SKU), sorted.
pub fn content_of(copy: &Copy) -> OrderContent {
    let mut items: Vec<ItemPick> = copy
        .lines
        .iter()
        .map(|line| ItemPick {
            name: line.name.clone(),
            variant: line.variation.clone(),
            quantity: u16::try_from(line.quantity).unwrap_or(u16::MAX),
            sku: (!line.seller_sku.is_empty()).then(|| line.seller_sku.clone()),
        })
        .collect();
    items.sort();
    OrderContent { items }
}

/// One group's share of the batch before its labels are ordered.
struct Taken<'p> {
    code: &'p str,
    name: &'p str,
    file_name: Option<&'p str>,
    label_order: &'p LabelOrder,
    orders: Vec<usize>,
}

/// Sort the kept copies of a batch by its plan; `couriers` name the couriers a filter compares and
/// a label order sorts by.
pub fn sort_batch(
    copies: &[Copy],
    kept: &[usize],
    plan: &Plan,
    batch: BatchId,
    couriers: &[Courier],
) -> SortedBatch {
    let mut remaining: Vec<usize> = kept.to_vec();
    remaining.sort_unstable();
    let mut taken: Vec<Taken<'_>> = Vec::new();
    for group in &plan.groups {
        let (mine, rest): (Vec<usize>, Vec<usize>) = remaining.iter().partition(|&&copy| {
            group
                .filter
                .as_ref()
                .is_none_or(|filter| evaluate_filter(&filter.condition, &copies[copy], couriers))
        });
        remaining = rest;
        taken.push(Taken {
            code: &group.code,
            name: &group.name,
            file_name: group.file_name.as_deref(),
            label_order: group.label_order.as_ref().unwrap_or(&plan.label_order),
            orders: mine,
        });
    }
    if !remaining.is_empty() {
        taken.push(Taken {
            code: REST_CODE,
            name: REST_NAME,
            file_name: None,
            label_order: &plan.label_order,
            orders: remaining,
        });
    }
    let groups = taken
        .into_iter()
        .filter(|taken| !taken.orders.is_empty())
        .map(|taken| {
            let Taken {
                code,
                name,
                file_name,
                label_order,
                orders,
            } = taken;
            let contents = runs(copies, &orders, label_order, couriers);
            let file = match file_name {
                Some(owner) => format!("{owner}.pdf"),
                None => suggested_file(batch, code, name, orders.len()),
            };
            SortedGroup {
                code: code.to_string(),
                name: name.to_string(),
                file,
                contents,
            }
        })
        .collect();
    SortedBatch { batch, groups }
}

/// A group's orders, given in reading position, sorted by `label_order`, then by content as text
/// (name first; upper case before lower case; a quantity as a number), then in reading position,
/// and cut into runs of one content.
fn runs(
    copies: &[Copy],
    orders: &[usize],
    label_order: &LabelOrder,
    couriers: &[Courier],
) -> Vec<ContentBlock> {
    let contents: Vec<OrderContent> = orders
        .iter()
        .map(|&copy| content_of(&copies[copy]))
        .collect();
    let mut same: HashMap<&OrderContent, usize> = HashMap::new();
    for content in &contents {
        *same.entry(content).or_default() += 1;
    }
    let values: Vec<SortValues> = orders
        .iter()
        .zip(&contents)
        .map(|(&copy, content)| {
            let sortable = Sortable {
                order: &copies[copy],
                content,
                content_orders: same[content],
            };
            label_order.values(&sortable, couriers)
        })
        .collect();
    let mut printing: Vec<usize> = (0..orders.len()).collect();
    printing.sort_by(|&a, &b| {
        label_order
            .compare(&values[a], &values[b])
            .then_with(|| contents[a].cmp(&contents[b]))
    });
    let mut runs: Vec<ContentBlock> = Vec::new();
    for at in printing {
        match runs.last_mut() {
            Some(run) if run.content == contents[at] => run.orders.push(orders[at]),
            _ => runs.push(ContentBlock {
                content: contents[at].clone(),
                orders: vec![orders[at]],
            }),
        }
    }
    runs
}

/// `{batch}-{code} {name} x{count}.pdf` by the default file-name rule; the rest has no code.
pub fn suggested_file(batch: BatchId, code: &str, name: &str, count: usize) -> String {
    let stem = if code == REST_CODE {
        format!("{batch} {name} x{count}")
    } else {
        format!("{batch}-{code} {name} x{count}")
    };
    format!("{}.pdf", default_file_name(&stem))
}

/// The default file-name rule (data/README.md): letters, digits, space, `-` and `_` stay, any
/// other character becomes a space, repeated spaces become one, the ends are trimmed, and the
/// name is cut at [`NAME_LIMIT`] characters.
pub fn default_file_name(text: &str) -> String {
    let spaced: String = text
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') {
                c
            } else {
                ' '
            }
        })
        .collect();
    let joined = spaced.split_whitespace().collect::<Vec<_>>().join(" ");
    joined
        .chars()
        .take(NAME_LIMIT)
        .collect::<String>()
        .trim_end()
        .to_string()
}

/// An owner's file name that cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileNameError {
    /// Empty, or with a character or a name Windows does not allow.
    NotAllowed { name: String },
    /// Two outputs of the batch would have the same name (upper and lower case count as the same).
    Twice { name: String },
}

impl fmt::Display for FileNameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileNameError::NotAllowed { name } => {
                write!(f, "\"{name}\" is not a file name Windows allows")
            }
            FileNameError::Twice { name } => {
                write!(f, "two files of the batch are named \"{name}\"")
            }
        }
    }
}

/// The batch's outputs must be valid Windows file names, unique when case is ignored.
pub fn check_file_names(files: &[String]) -> Result<(), FileNameError> {
    let mut seen: Vec<String> = Vec::new();
    for file in files {
        let stem = file.strip_suffix(".pdf").unwrap_or(file);
        if !allowed_on_windows(stem) {
            return Err(FileNameError::NotAllowed { name: file.clone() });
        }
        let folded = file.to_lowercase();
        if seen.contains(&folded) {
            return Err(FileNameError::Twice { name: file.clone() });
        }
        seen.push(folded);
    }
    Ok(())
}

fn allowed_on_windows(stem: &str) -> bool {
    const RESERVED: [&str; 22] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    !stem.trim().is_empty()
        && !stem.ends_with(['.', ' '])
        && !stem.chars().any(|c| {
            c.is_control() || matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        })
        && !RESERVED
            .iter()
            .any(|reserved| stem.eq_ignore_ascii_case(reserved))
}
