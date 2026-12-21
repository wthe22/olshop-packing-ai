//! The evaluator: whether an order's item or order-level fields match a condition, with no
//! value meaning no match for dates and times.

use std::collections::BTreeSet;

use jiff::civil::{Date, DateTime};

use super::condition::{Condition, NumberOp, TextOp};
use super::parser::{is_clock_form, is_date_form, is_datetime_form};
use crate::ids::TrackingId;
use crate::names::Names;
use crate::workflows::courier_name;

fn text_match(field_value: &str, op: TextOp, literal: &str) -> bool {
    let value = field_value.trim().to_lowercase();
    let want = literal.to_lowercase();
    match op {
        TextOp::Contains => value.contains(&want),
        TextOp::Equals => value == want,
        TextOp::StartsWith => value.starts_with(&want),
    }
}

/// The product name and the Seller SKU: the Shopee-style instant label breaks them at any character,
/// dropping a space the break fell on, so a filter compares them with every space taken out of both
/// sides.
const SPACELESS_FIELDS: [&str; 2] = ["name", "seller_sku"];

fn field_text_match(field: &str, field_value: &str, op: TextOp, literal: &str) -> bool {
    if !SPACELESS_FIELDS.contains(&field) {
        return text_match(field_value, op, literal);
    }
    let spaceless = |text: &str| {
        text.chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    text_match(&spaceless(field_value), op, &spaceless(literal))
}

fn number_match(field_value: i64, op: NumberOp, literal: i64) -> bool {
    match op {
        NumberOp::Eq => field_value == literal,
        NumberOp::Ne => field_value != literal,
        NumberOp::Lt => field_value < literal,
        NumberOp::Le => field_value <= literal,
        NumberOp::Gt => field_value > literal,
        NumberOp::Ge => field_value >= literal,
    }
}

fn ord_match<T: Ord>(left: &T, op: NumberOp, right: &T) -> bool {
    match op {
        NumberOp::Eq => left == right,
        NumberOp::Ne => left != right,
        NumberOp::Lt => left < right,
        NumberOp::Le => left <= right,
        NumberOp::Gt => left > right,
        NumberOp::Ge => left >= right,
    }
}

enum TimeLiteral {
    Date(Date),
    Clock(i8, i8),
    DateTime(DateTime),
}

/// Only called on a canonical, already-validated value; `None` would mean a hand-built AST.
fn time_literal(value: &str) -> Option<TimeLiteral> {
    if is_datetime_form(value) {
        let date: Date = value[..10].parse().ok()?;
        let hour: i8 = value[11..13].parse().ok()?;
        let minute: i8 = value[14..16].parse().ok()?;
        Some(TimeLiteral::DateTime(date.at(hour, minute, 0, 0)))
    } else if is_date_form(value) {
        Some(TimeLiteral::Date(value.parse().ok()?))
    } else if is_clock_form(value) {
        Some(TimeLiteral::Clock(
            value[..2].parse().ok()?,
            value[3..5].parse().ok()?,
        ))
    } else {
        None
    }
}

/// No value means no match, for every operator (04-rules-file "Date and time values").
fn time_match(field_value: Option<DateTime>, op: NumberOp, literal: &str) -> bool {
    let Some(field_value) = field_value else {
        return false;
    };
    match time_literal(literal) {
        Some(TimeLiteral::Date(right)) => ord_match(&field_value.date(), op, &right),
        Some(TimeLiteral::Clock(hour, minute)) => ord_match(
            &(field_value.hour(), field_value.minute()),
            op,
            &(hour, minute),
        ),
        // Exact moment: the field keeps its seconds, so 14:00:30 < "14:00" is false.
        Some(TimeLiteral::DateTime(right)) => ord_match(&field_value, op, &right),
        None => false,
    }
}

/// The text of an order-level field, or of one line's item field; `None` for another field.
fn order_text<'o>(order: &'o crate::orders::Order, field: &str) -> Option<&'o str> {
    match field {
        "courier" => Some(order.courier.as_deref().unwrap_or("")),
        "order_id" => Some(order.order_id.as_str()),
        // An order with no tracking ID matches text as the empty string.
        "tracking_id" => Some(order.tracking_id.as_ref().map_or("", TrackingId::as_str)),
        _ => None,
    }
}

fn item_text(order: &crate::orders::Order, field: &str, op: TextOp, literal: &str) -> bool {
    order.lines.iter().any(|line| {
        let value = match field {
            "name" => &line.name,
            "display_name" => &line.display_name,
            "variation" => &line.variation,
            "seller_sku" => &line.seller_sku,
            _ => return false,
        };
        field_text_match(field, value, op, literal)
    })
}

/// Evaluate a condition against an order (item fields: "at least one line matches").
pub fn evaluate(cond: &Condition, order: &crate::orders::Order) -> bool {
    match cond {
        Condition::Not(operand) => !evaluate(operand, order),
        Condition::And(operands) => operands.iter().all(|o| evaluate(o, order)),
        Condition::Or(operands) => operands.iter().any(|o| evaluate(o, order)),
        Condition::Text { field, op, value } => match order_text(order, field) {
            Some(text) => text_match(text, *op, value),
            None => item_text(order, field, *op, value),
        },
        // No value is the empty text: `equals ""` is the same test.
        Condition::Empty { field } => match order_text(order, field) {
            Some(text) => text_match(text, TextOp::Equals, ""),
            None => item_text(order, field, TextOp::Equals, ""),
        },
        Condition::Number { field, op, value } => match field.as_str() {
            "line_quantity" => order
                .lines
                .iter()
                .any(|line| number_match(line.quantity, *op, *value)),
            "total_quantity" => number_match(order.total_quantity(), *op, *value),
            "distinct_items" => number_match(order.distinct_items(), *op, *value),
            _ => false,
        },
        Condition::Time { field, op, value } => match field.as_str() {
            "ship_by" => time_match(order.ship_by, *op, value),
            _ => false,
        },
    }
}

/// Every field name appearing in the condition.
pub fn fields_used(cond: &Condition) -> BTreeSet<String> {
    let mut used = BTreeSet::new();
    collect_fields(cond, &mut used);
    used
}

fn collect_fields(cond: &Condition, used: &mut BTreeSet<String>) {
    match cond {
        Condition::Text { field, .. }
        | Condition::Empty { field }
        | Condition::Number { field, .. }
        | Condition::Time { field, .. } => {
            used.insert(field.clone());
        }
        Condition::Not(operand) => collect_fields(operand, used),
        Condition::And(operands) | Condition::Or(operands) => {
            for operand in operands {
                collect_fields(operand, used);
            }
        }
    }
}

/// What a filter reads from an order (conditions.md, *Fields*).
pub trait FilterFields {
    fn lines(&self) -> Vec<FilterLine<'_>>;
    /// The courier's code; empty when no courier is named.
    fn courier(&self) -> &str;
    fn order_id(&self) -> &str;
    /// Empty when the label printed none.
    fn tracking_id(&self) -> &str;
    fn ship_by(&self) -> Option<Date>;
    /// The account the order was read as; empty before it has one.
    fn account(&self) -> &str;
    /// The listed shop found on its label; empty when it printed no sender.
    fn shop(&self) -> &str;
    /// The receiver's province, city and district as the label prints them, joined by `, `.
    fn address(&self) -> String;
}

/// One item line as a filter reads it.
pub struct FilterLine<'a> {
    pub name: &'a str,
    pub variation: &'a str,
    pub seller_sku: &'a str,
    pub quantity: i64,
}

/// Whether a text field passes `test`: an order-level field, or an item field on one line. The
/// courier is its code; [`evaluate_filter`] gives `contains` and `starts_with` its name.
fn filter_text(
    order: &dyn FilterFields,
    field: &str,
    names: Names<'_>,
    test: impl Fn(&str) -> bool,
) -> bool {
    if field == "address" {
        return test(&order.address());
    }
    let single = match field {
        "courier" => Some(order.courier()),
        "order_id" => Some(order.order_id()),
        "tracking_id" => Some(order.tracking_id()),
        "account" => Some(order.account()),
        "shop" => Some(order.shop()),
        _ => None,
    };
    if let Some(text) = single {
        return test(text);
    }
    order.lines().iter().any(|line| {
        let text = match field {
            "name" => line.name.to_string(),
            "display_name" => names.separators.display_name(line.name, line.variation),
            "variation" => line.variation.to_string(),
            "seller_sku" => line.seller_sku.to_string(),
            _ => return false,
        };
        test(&text)
    })
}

/// Evaluate a filter of `packing-workflows.toml`, a one-off group or a search: an item field is
/// true when one line matches; a field with no value matches no comparison. `courier equals`
/// compares the code; `contains` and `starts_with` compare the courier's name in `names`, so
/// "J&T" finds J&T Express and J&T Cargo.
pub fn evaluate_filter(cond: &Condition, order: &dyn FilterFields, names: Names<'_>) -> bool {
    match cond {
        Condition::Not(operand) => !evaluate_filter(operand, order, names),
        Condition::And(operands) => operands.iter().all(|o| evaluate_filter(o, order, names)),
        Condition::Or(operands) => operands.iter().any(|o| evaluate_filter(o, order, names)),
        Condition::Text { field, op, value } if field == "courier" && *op != TextOp::Equals => {
            let code = order.courier();
            !code.is_empty() && text_match(courier_name(names.couriers, code), *op, value)
        }
        Condition::Text { field, op, value } => filter_text(order, field, names, |text| {
            field_text_match(field, text, *op, value)
        }),
        Condition::Empty { field } => {
            filter_text(order, field, names, |text| text.trim().is_empty())
        }
        Condition::Number { field, op, value } => match field.as_str() {
            "line_quantity" => order
                .lines()
                .iter()
                .any(|line| number_match(line.quantity, *op, *value)),
            // The units of the lines, not the printed `Qty Total`, which the Shopee-style slip
            // does not print.
            "total_quantity" => {
                let total = order.lines().iter().map(|line| line.quantity).sum();
                number_match(total, *op, *value)
            }
            "distinct_items" => number_match(order.lines().len() as i64, *op, *value),
            _ => false,
        },
        Condition::Time { field, op, value } => match (field.as_str(), order.ship_by()) {
            ("ship_by", Some(date)) => value
                .parse::<Date>()
                .is_ok_and(|literal| ord_match(&date, *op, &literal)),
            _ => false,
        },
    }
}
