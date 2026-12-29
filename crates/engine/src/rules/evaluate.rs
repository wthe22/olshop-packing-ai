//! The evaluator: whether an order's item or order-level fields match a condition; a date that is
//! not there matches none.

use jiff::civil::Date;

use super::condition::{Condition, NumberOp, TextOp};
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

/// Evaluate a filter of a sort rule or of a search: an item field is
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
