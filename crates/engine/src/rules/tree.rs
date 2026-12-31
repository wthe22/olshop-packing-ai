//! Condition text <-> boxes tree: the group, row
//! and value shapes the window shows, built with the engine's parser and printer.

use serde::{Deserialize, Serialize};

use super::parser::is_date;
use super::{Condition, FilterError, IS_EMPTY, NumberOp, TextOp, format_condition, parse_filter};

/// A group's kind: **All of these** (`and`) or **Any of these** (`or`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupKind {
    All,
    Any,
}

/// A group: its kind, a **not** flag and its rows and nested groups.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    pub kind: GroupKind,
    pub not: bool,
    pub children: Vec<Node>,
}

/// One item of a group: a row or a nested group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Node {
    Group(Group),
    Row(Row),
}

/// One comparison `field · operator · value`, with a **not** flag.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub not: bool,
    /// The field name as the printer writes it (lowercased), e.g. `name`.
    pub field: String,
    /// The operator as its canonical text (`contains`, `equals`, `starts_with`, `is_empty`,
    /// `=`, `!=`, `<`, `<=`, `>`, `>=`).
    pub operator: String,
    pub value: RowValue,
}

/// A row's value, tagged by the field type (text, whole number, date/time); `is_empty` takes
/// none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowValue {
    Text(String),
    Number(i64),
    Time(String),
    NoValue,
}

/// The boxes of one condition: a root group ("Every condition starts as one *All of
/// these* group").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tree {
    pub root: Group,
}

/// A comparison as a row (the `not` flag stays `false`; the caller folds `not` in).
fn leaf_row(cond: &Condition) -> Row {
    match cond {
        Condition::Text { field, op, value } => Row {
            not: false,
            field: field.clone(),
            operator: op.as_str().to_string(),
            value: RowValue::Text(value.clone()),
        },
        Condition::Empty { field } => Row {
            not: false,
            field: field.clone(),
            operator: IS_EMPTY.to_string(),
            value: RowValue::NoValue,
        },
        Condition::Number { field, op, value } => Row {
            not: false,
            field: field.clone(),
            operator: op.as_str().to_string(),
            value: RowValue::Number(*value),
        },
        Condition::Time { field, op, value } => Row {
            not: false,
            field: field.clone(),
            operator: op.as_str().to_string(),
            value: RowValue::Time(value.clone()),
        },
        Condition::Not(_) | Condition::And(_) | Condition::Or(_) => {
            unreachable!("only a comparison has a row")
        }
    }
}

/// Condition -> node. `not` folds onto a comparison (a row's flag) or onto a group of the same
/// kind; `not not …` cannot fold, so it wraps the inner node in a group (every valid
/// text can be shown as boxes).
fn to_node(cond: &Condition) -> Node {
    match cond {
        Condition::Text { .. }
        | Condition::Empty { .. }
        | Condition::Number { .. }
        | Condition::Time { .. } => Node::Row(leaf_row(cond)),
        Condition::And(operands) => Node::Group(Group {
            kind: GroupKind::All,
            not: false,
            children: operands.iter().map(to_node).collect(),
        }),
        Condition::Or(operands) => Node::Group(Group {
            kind: GroupKind::Any,
            not: false,
            children: operands.iter().map(to_node).collect(),
        }),
        Condition::Not(inner) => match inner.as_ref() {
            Condition::Text { .. }
            | Condition::Empty { .. }
            | Condition::Number { .. }
            | Condition::Time { .. } => {
                let mut row = leaf_row(inner);
                row.not = true;
                Node::Row(row)
            }
            Condition::And(operands) => Node::Group(Group {
                kind: GroupKind::All,
                not: true,
                children: operands.iter().map(to_node).collect(),
            }),
            Condition::Or(operands) => Node::Group(Group {
                kind: GroupKind::Any,
                not: true,
                children: operands.iter().map(to_node).collect(),
            }),
            Condition::Not(_) => Node::Group(Group {
                kind: GroupKind::All,
                not: true,
                children: vec![to_node(inner)],
            }),
        },
    }
}

/// Parse a filter and show it as boxes.
pub fn filter_to_tree(text: &str) -> Result<Tree, FilterError> {
    Ok(tree_of(&parse_filter(text)?))
}

fn tree_of(condition: &Condition) -> Tree {
    let node = to_node(condition);
    let root = match node {
        Node::Group(group) => group,
        row @ Node::Row(_) => Group {
            kind: GroupKind::All,
            not: false,
            children: vec![row],
        },
    };
    Tree { root }
}

/// A group as a condition; an empty group is an error. A group
/// with a single child is that child, not a one-element `and`/`or`: the printer would wrap a
/// one-element `and`/`or` in parentheses under a `not` (`not not a` must stay `not not a`, not
/// `not (not a)`).
fn group_condition(group: &Group) -> Result<Condition, FilterError> {
    if group.children.is_empty() {
        return Err(FilterError::new(
            "A group has no conditions. Add one or remove the group.",
        ));
    }
    let mut operands = Vec::with_capacity(group.children.len());
    for child in &group.children {
        operands.push(node_condition(child)?);
    }
    let inner = if operands.len() == 1 {
        operands.pop().expect("one operand")
    } else {
        match group.kind {
            GroupKind::All => Condition::And(operands),
            GroupKind::Any => Condition::Or(operands),
        }
    };
    Ok(if group.not {
        Condition::Not(Box::new(inner))
    } else {
        inner
    })
}

fn node_condition(node: &Node) -> Result<Condition, FilterError> {
    match node {
        Node::Group(group) => group_condition(group),
        Node::Row(row) => {
            let leaf = row_condition(row)?;
            Ok(if row.not {
                Condition::Not(Box::new(leaf))
            } else {
                leaf
            })
        }
    }
}

fn row_condition(row: &Row) -> Result<Condition, FilterError> {
    let field = row.field.trim().to_lowercase();
    match &row.value {
        RowValue::Text(value) => {
            let op = TextOp::parse(&row.operator.trim().to_lowercase()).ok_or_else(|| {
                FilterError::new(format!(
                    "unknown text operator \"{}\" for \"{field}\"",
                    row.operator
                ))
            })?;
            Ok(Condition::Text {
                field,
                op,
                value: value.clone(),
            })
        }
        RowValue::NoValue if row.operator.trim().eq_ignore_ascii_case(IS_EMPTY) => {
            Ok(Condition::Empty { field })
        }
        RowValue::NoValue => Err(FilterError::new(format!(
            "the operator \"{}\" of \"{field}\" needs a value",
            row.operator
        ))),
        RowValue::Number(value) => {
            let op = number_op(row, &field)?;
            Ok(Condition::Number {
                field,
                op,
                value: *value,
            })
        }
        RowValue::Time(value) => {
            let op = number_op(row, &field)?;
            // *Ship by* is the one date field. Said here, as the parser would name a place in a text
            // that boxes do not show.
            if !is_date(value) {
                return Err(FilterError::new(
                    "Ship by needs a date typed as yyyy-mm-dd, for example 2026-12-31.",
                ));
            }
            Ok(Condition::Time {
                field,
                op,
                value: value.clone(),
            })
        }
    }
}

fn number_op(row: &Row, field: &str) -> Result<NumberOp, FilterError> {
    NumberOp::parse(row.operator.trim()).ok_or_else(|| {
        FilterError::new(format!(
            "unknown number operator \"{}\" for \"{field}\"",
            row.operator
        ))
    })
}

/// Show boxes as filter text, checked by the filter grammar.
pub fn tree_to_filter(tree: &Tree) -> Result<String, FilterError> {
    // The outer group cannot be removed.
    if tree.root.children.is_empty() {
        return Err(FilterError::new("Add a condition."));
    }
    let condition = group_condition(&tree.root)?;
    let text = format_condition(&condition);
    parse_filter(&text)?;
    Ok(text)
}
