//! Syntax 1 of the sort rules, which no file names: `name contains "x"`, `courier is_empty`,
//! `total_quantity = 1`. Read only to be written in the words of today, so that every label stays in
//! the group it was in.

use super::condition::{Condition, Field, FieldKind, NumberOp, Quantifier, Scope, TextOp};
use super::error::FilterError;
use super::parser::Parser;
use super::printer::format_condition;
use super::tokenizer::TokenKind;

/// The item fields of syntax 1 that have another name now, the old and the new.
const RENAMED: [(&str, &str); 3] = [
    ("variation", "variant"),
    ("seller_sku", "sku"),
    ("line_quantity", "quantity"),
];

/// The name of today of a field of syntax 1, in lower case; one that kept its name, and a word that
/// is no field, is itself.
fn field_name_now(name: &str) -> &str {
    (RENAMED.iter())
        .find(|(old, _)| *old == name)
        .map_or(name, |(_, new)| new)
}

/// A key of a label order of syntax 1 (`variation asc`) in the words of today.
pub fn convert_sort_key(text: &str) -> String {
    let field = text.split_whitespace().next().unwrap_or_default();
    match field_name_now(&field.to_lowercase()) {
        now if now.eq_ignore_ascii_case(field) => text.to_string(),
        now => text.replacen(field, now, 1),
    }
}

/// A filter of syntax 1 in the words of today; on a text syntax 1 refused the error says what was to
/// be typed then, and where.
pub fn convert_filter(text: &str) -> Result<String, FilterError> {
    let parsed = Parser::read(text, comparison)?;
    Ok(format_condition(&rewritten(parsed)))
}

/// A comparison of syntax 1 as it is said today. One on an item's field looked at the items on its
/// own: `items.any( … )`.
fn comparison(parser: &mut Parser) -> Result<Condition, FilterError> {
    let token = parser.peek();
    let name = token.text.to_lowercase();
    let renamed_since = RENAMED.iter().any(|(_, new)| *new == name);
    let field = Field::named(field_name_now(&name))
        .filter(|_| token.kind == TokenKind::Word && !renamed_since);
    let Some(field) = field else {
        return Err(parser.no_field());
    };
    parser.advance();
    let condition = match field.kind() {
        FieldKind::Text => text_comparison(parser, field, &name)?,
        FieldKind::Number => {
            let (op, sign) = number_op(parser, &name)?;
            let value =
                parser.whole_number(&format!("Type a whole number after {name} {sign}."))?;
            Condition::Number { field, op, value }
        }
        FieldKind::Date => {
            let (op, sign) = number_op(parser, &name)?;
            let value = parser.date(&format!(
                "Type a date in quotes after {name} {sign}, for example \"2026-12-31\"."
            ))?;
            match op {
                // A label with no date passed no comparison, `!=` included.
                NumberOp::Ne => Condition::any_of(
                    [NumberOp::Lt, NumberOp::Gt]
                        .map(|op| Condition::Date { field, op, value })
                        .to_vec(),
                ),
                _ => Condition::Date { field, op, value },
            }
        }
    };
    Ok(match field.scope() {
        Scope::Order => condition,
        Scope::Item => Condition::Items {
            quantifier: Quantifier::Any,
            inner: Box::new(condition),
        },
    })
}

fn text_comparison(
    parser: &mut Parser,
    field: Field,
    name: &str,
) -> Result<Condition, FilterError> {
    let word = parser.peek().text.to_lowercase();
    let op = match word.as_str() {
        "equals" | "is_empty" => Some(TextOp::Equal),
        "contains" => Some(TextOp::Contains),
        "starts_with" => Some(TextOp::StartsWith),
        _ => None,
    }
    .filter(|_| parser.peek().kind == TokenKind::Word);
    let Some(op) = op else {
        return Err(parser.mistake(format!(
            "After {name}, type one of these: contains, equals, starts_with, is_empty."
        )));
    };
    parser.advance();
    let value = match word.as_str() {
        "is_empty" => String::new(),
        _ => parser.quoted(&format!("Type the text in quotes after {name} {word}."))?,
    };
    // The name of no courier held no text, not even the empty one.
    Ok(match (field, op, value.as_str()) {
        (Field::Courier, TextOp::Contains | TextOp::StartsWith, "") => Condition::Text {
            field,
            op: TextOp::NotEqual,
            value,
        },
        _ => Condition::Text { field, op, value },
    })
}

/// The operator after a number or date field, and its sign as syntax 1 wrote it.
fn number_op(parser: &mut Parser, name: &str) -> Result<(NumberOp, String), FilterError> {
    let token = parser.peek();
    let op = match token.text.as_str() {
        "=" => Some(NumberOp::Eq),
        "==" => None,
        other => NumberOp::parse(other),
    }
    .filter(|_| token.kind == TokenKind::Op);
    let Some(op) = op else {
        return Err(parser.mistake(format!(
            "After {name}, type one of these: =, !=, <, <=, >, >=."
        )));
    };
    Ok((op, parser.advance().text))
}

/// The condition as the owner would type it today: `not` on a text that equals is `!=`, and
/// neighbours of one `or` that each ask for an item share one `items.any( … )`.
fn rewritten(condition: Condition) -> Condition {
    match condition {
        Condition::Not(operand) => match rewritten(*operand) {
            Condition::Text {
                field,
                op: TextOp::Equal,
                value,
            } => Condition::Text {
                field,
                op: TextOp::NotEqual,
                value,
            },
            other => Condition::Not(Box::new(other)),
        },
        Condition::And(operands) => {
            Condition::all_of(operands.into_iter().map(rewritten).collect())
        }
        Condition::Or(operands) => {
            let mut joined: Vec<Condition> = Vec::new();
            for operand in operands.into_iter().map(rewritten) {
                match (joined.pop(), operand) {
                    (
                        Some(Condition::Items { inner: before, .. }),
                        Condition::Items { quantifier, inner },
                    ) => joined.push(Condition::Items {
                        quantifier,
                        inner: Box::new(Condition::any_of(vec![*before, *inner])),
                    }),
                    (before, operand) => {
                        joined.extend(before);
                        joined.push(operand);
                    }
                }
            }
            Condition::any_of(joined)
        }
        other => other,
    }
}
