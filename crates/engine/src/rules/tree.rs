//! Filter text <-> the boxes the window shows: the box, row and value shapes, built with the
//! engine's parser and printer.

use serde::{Deserialize, Serialize};

use super::condition::{Field, Scope};
use super::parser::date_of;
use super::{Condition, FilterError, NumberOp, Quantifier, TextOp, format_condition, parse_filter};

/// A box's kind: **All of these** (`and`) or **Any of these** (`or`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupKind {
    All,
    Any,
}

/// A box: its kind, a **not** flag and its rows and the boxes in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    pub kind: GroupKind,
    pub not: bool,
    /// **Every item** (`items.all`) or **Any item** (`items.any`): every row in it is about the same
    /// item. None: a plain box.
    pub items: Option<Quantifier>,
    pub children: Vec<Node>,
}

/// One part of a box: a row or a box in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Node {
    Group(Group),
    Row(Row),
}

/// One comparison `field · operator · value`, with a **not** flag. On an item's field outside an
/// items box it is true when at least one item passes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub not: bool,
    /// The field name as the printer writes it, e.g. `name`.
    pub field: String,
    /// The operator as the filter writes it: `==`, `contains` and `starts_with` of a text, whose
    /// `!=` is the **not** flag; `==`, `!=`, `<`, `<=`, `>` and `>=` of a number or a date.
    pub operator: String,
    pub value: RowValue,
}

/// A row's value, tagged by the field type (text, whole number, date).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowValue {
    Text(String),
    Number(i64),
    Time(String),
}

/// The boxes of one condition: a root box, always a plain one ("Every condition starts as one *All
/// of these* box").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tree {
    pub root: Group,
}

/// A comparison as a row; none for what is no comparison. A text that is not equal is the row that is
/// equal, flagged **not**.
fn comparison_row(condition: &Condition) -> Option<Row> {
    let (not, field, operator, value) = match condition {
        Condition::Text {
            field,
            op: TextOp::NotEqual,
            value,
        } => (
            true,
            field,
            TextOp::Equal.as_str(),
            RowValue::Text(value.clone()),
        ),
        Condition::Text { field, op, value } => {
            (false, field, op.as_str(), RowValue::Text(value.clone()))
        }
        Condition::Number { field, op, value } => {
            (false, field, op.as_str(), RowValue::Number(*value))
        }
        Condition::Date { field, op, value } => {
            (false, field, op.as_str(), RowValue::Time(value.to_string()))
        }
        _ => return None,
    };
    Some(Row {
        not,
        field: field.as_str().to_string(),
        operator: operator.to_string(),
        value,
    })
}

/// A condition as a row, when one row says it. Outside an items box a row on an item's field asks for
/// one item that passes, so `items.any( )` around a comparison without **not** is that row.
fn to_row(condition: &Condition) -> Option<Row> {
    match condition {
        Condition::Items {
            quantifier: Quantifier::Any,
            inner,
        } => comparison_row(inner).filter(|row| !row.not),
        other => comparison_row(other),
    }
}

/// Condition -> node. `not` folds onto a row's or a box's flag; `not not …` cannot fold, so it
/// wraps the inner node in a box (every valid text can be shown as boxes).
fn to_node(condition: &Condition) -> Node {
    if let Some(row) = to_row(condition) {
        return Node::Row(row);
    }
    match condition {
        Condition::Not(inner) => match to_row(inner) {
            Some(row) => Node::Row(Row {
                not: !row.not,
                ..row
            }),
            None => Node::Group(Group {
                not: true,
                ..to_box(inner)
            }),
        },
        other => Node::Group(to_box(other)),
    }
}

fn to_box(condition: &Condition) -> Group {
    match condition {
        Condition::Items { quantifier, inner } => Group {
            items: Some(*quantifier),
            ..plain_box(inner)
        },
        other => plain_box(other),
    }
}

/// The parts of an `and` or an `or` in their box; anything else is the one part of a box.
fn plain_box(condition: &Condition) -> Group {
    let (kind, children) = match condition {
        Condition::And(operands) => (GroupKind::All, operands.iter().map(to_node).collect()),
        Condition::Or(operands) => (GroupKind::Any, operands.iter().map(to_node).collect()),
        other => (GroupKind::All, vec![to_node(other)]),
    };
    Group {
        kind,
        not: false,
        items: None,
        children,
    }
}

/// Parse a filter and show it as boxes.
pub fn filter_to_tree(text: &str) -> Result<Tree, FilterError> {
    let root = match to_node(&parse_filter(text)?) {
        Node::Group(group) if group.items.is_none() => group,
        node => Group {
            kind: GroupKind::All,
            not: false,
            items: None,
            children: vec![node],
        },
    };
    Ok(Tree { root })
}

/// A box as a condition, `scope` being what its rows are read from; an empty box is an error.
fn box_condition(group: &Group, scope: Scope) -> Result<Condition, FilterError> {
    if group.children.is_empty() {
        return Err(FilterError::new(
            "A condition group is empty. Add a condition to it or remove it.",
        ));
    }
    let inside = group.items.map_or(scope, |_| Scope::Item);
    let operands = (group.children.iter())
        .map(|child| match child {
            Node::Group(group) => box_condition(group, inside),
            Node::Row(row) => row_condition(row, inside),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let joined = match group.kind {
        GroupKind::All => Condition::all_of(operands),
        GroupKind::Any => Condition::any_of(operands),
    };
    let condition = match group.items {
        Some(quantifier) => Condition::Items {
            quantifier,
            inner: Box::new(joined),
        },
        None => joined,
    };
    Ok(match group.not {
        true => Condition::Not(Box::new(condition)),
        false => condition,
    })
}

fn row_condition(row: &Row, scope: Scope) -> Result<Condition, FilterError> {
    let field = Field::named(&row.field)
        .ok_or_else(|| FilterError::new(format!("There is no field \"{}\".", row.field)))?;
    let comparison = comparison(row, field)?;
    let condition = match (scope, field.scope()) {
        (Scope::Order, Scope::Item) => Condition::Items {
            quantifier: Quantifier::Any,
            inner: Box::new(comparison),
        },
        _ => comparison,
    };
    Ok(match condition {
        condition if !row.not => condition,
        Condition::Text {
            field,
            op: TextOp::Equal,
            value,
        } => Condition::Text {
            field,
            op: TextOp::NotEqual,
            value,
        },
        condition => Condition::Not(Box::new(condition)),
    })
}

/// A row's comparison, without its **not** flag.
fn comparison(row: &Row, field: Field) -> Result<Condition, FilterError> {
    match &row.value {
        RowValue::Text(value) => Ok(Condition::Text {
            field,
            op: TextOp::parse(&row.operator)
                .filter(|op| *op != TextOp::NotEqual)
                .ok_or_else(|| unknown_operator(row))?,
            value: value.clone(),
        }),
        RowValue::Number(value) => Ok(Condition::Number {
            field,
            op: number_op(row)?,
            value: *value,
        }),
        RowValue::Time(value) => Ok(Condition::Date {
            field,
            op: number_op(row)?,
            // *Ship by* is the one date field. Said here, as the parser would name a place in a text
            // that boxes do not show.
            value: date_of(value).ok_or_else(|| {
                FilterError::new(
                    "Ship by needs a date typed as yyyy-mm-dd, for example 2026-12-31.",
                )
            })?,
        }),
    }
}

fn number_op(row: &Row) -> Result<NumberOp, FilterError> {
    NumberOp::parse(&row.operator).ok_or_else(|| unknown_operator(row))
}

fn unknown_operator(row: &Row) -> FilterError {
    FilterError::new(format!(
        "unknown operator \"{}\" for \"{}\"",
        row.operator, row.field
    ))
}

/// Show boxes as filter text, checked by the filter grammar; boxes have no text yet, so a mistake
/// names no place.
pub fn tree_to_filter(tree: &Tree) -> Result<String, FilterError> {
    // The outer box cannot be removed.
    if tree.root.children.is_empty() {
        return Err(FilterError::new("Add a condition."));
    }
    let text = format_condition(&box_condition(&tree.root, Scope::Order)?);
    parse_filter(&text).map_err(|error| FilterError::new(error.message))?;
    Ok(text)
}
