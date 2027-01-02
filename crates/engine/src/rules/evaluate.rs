//! The evaluator: whether an order passes a condition.

use jiff::civil::Date;

use super::condition::{Condition, Field, NumberOp, Quantifier, TextOp};
use crate::ids::OrderId;
use crate::names::Names;
use crate::text::spaceless;
use crate::workflows::courier_name;

/// What a filter reads from an order (conditions.md, *Fields*).
pub trait FilterFields {
    fn lines(&self) -> Vec<FilterLine<'_>>;
    /// The courier's code; empty when no courier is named.
    fn courier(&self) -> &str;
    fn order_id(&self) -> &str;
    /// The label's other Order IDs: `order_id` is every one of them.
    fn other_order_ids(&self) -> &[OrderId] {
        &[]
    }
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

/// Evaluate a filter of a sort rule or of a search. `names` gives `courier.contains` and
/// `.starts_with` the courier's name, so "J&T" finds J&T Express and J&T Cargo; `courier ==`
/// compares its code.
pub fn evaluate_filter(condition: &Condition, order: &dyn FilterFields, names: Names<'_>) -> bool {
    Reader {
        order,
        item: None,
        names,
    }
    .passes(condition)
}

/// What a comparison reads: the order, and, inside `items.all( )` and `items.any( )`, the one item
/// it is about.
struct Reader<'a> {
    order: &'a dyn FilterFields,
    item: Option<&'a FilterLine<'a>>,
    names: Names<'a>,
}

impl Reader<'_> {
    fn passes(&self, condition: &Condition) -> bool {
        match condition {
            Condition::Not(operand) => !self.passes(operand),
            Condition::And(operands) => operands.iter().all(|one| self.passes(one)),
            Condition::Or(operands) => operands.iter().any(|one| self.passes(one)),
            Condition::Items { quantifier, inner } => {
                let lines = self.order.lines();
                let passes = |line: &FilterLine<'_>| {
                    Reader {
                        order: self.order,
                        item: Some(line),
                        names: self.names,
                    }
                    .passes(inner)
                };
                match quantifier {
                    Quantifier::All => !lines.is_empty() && lines.iter().all(passes),
                    Quantifier::Any => lines.iter().any(passes),
                }
            }
            Condition::Text { field, op, value } => self.text_passes(*field, *op, value),
            Condition::Number { field, op, value } => compares(self.number(*field), *op, *value),
            Condition::Date { op, value, .. } => compares(self.order.ship_by(), *op, *value),
        }
    }

    fn text_passes(&self, field: Field, op: TextOp, value: &str) -> bool {
        let want = fold(field, value);
        match op {
            TextOp::Equal => self.any_text(field, op, |text| text == want),
            TextOp::NotEqual => !self.any_text(field, op, |text| text == want),
            TextOp::Contains => self.any_text(field, op, |text| text.contains(&want)),
            TextOp::StartsWith => self.any_text(field, op, |text| text.starts_with(&want)),
        }
    }

    /// Whether the field's value, as it is compared, passes `test`; a label of several Order IDs
    /// passes with one of them.
    fn any_text(&self, field: Field, op: TextOp, test: impl Fn(&str) -> bool) -> bool {
        let test = |text: &str| test(&fold(field, text.trim()));
        let of_item = |read: &dyn Fn(&FilterLine<'_>) -> String| {
            self.item.is_some_and(|line| test(&read(line)))
        };
        match field {
            Field::Courier => test(match (self.order.courier(), op.is_method()) {
                ("", _) => "",
                (code, true) => courier_name(self.names.couriers, code),
                (code, false) => code,
            }),
            Field::OrderId => {
                let others = self.order.other_order_ids().iter().map(OrderId::as_str);
                std::iter::once(self.order.order_id())
                    .chain(others)
                    .any(test)
            }
            Field::TrackingId => test(self.order.tracking_id()),
            Field::Account => test(self.order.account()),
            Field::Shop => test(self.order.shop()),
            Field::Address => test(&self.order.address()),
            Field::Name => of_item(&|line| line.name.to_string()),
            Field::DisplayName => {
                of_item(&|line| (self.names.separators).display_name(line.name, line.variation))
            }
            Field::Variant => of_item(&|line| line.variation.to_string()),
            Field::Sku => of_item(&|line| line.seller_sku.to_string()),
            Field::ShipBy | Field::TotalQuantity | Field::DistinctItems | Field::Quantity => false,
        }
    }

    fn number(&self, field: Field) -> Option<i64> {
        match field {
            // The units of the lines, not the printed `Qty Total`, which the Shopee-style slip
            // does not print.
            Field::TotalQuantity => Some(self.order.lines().iter().map(|l| l.quantity).sum()),
            Field::DistinctItems => Some(self.order.lines().len() as i64),
            Field::Quantity => self.item.map(|line| line.quantity),
            _ => None,
        }
    }
}

/// A text as it is compared, upper and lower case the same. The Shopee-style instant label breaks a
/// product name and a Seller SKU at any character, dropping a space the break fell on, so those two
/// are compared with every space taken out.
fn fold(field: Field, text: &str) -> String {
    match field {
        Field::Name | Field::Sku => spaceless(text).to_lowercase(),
        _ => text.to_lowercase(),
    }
}

/// An order with no value passes `!=` alone, the opposite of `==`.
fn compares<T: PartialOrd>(value: Option<T>, op: NumberOp, literal: T) -> bool {
    match op {
        NumberOp::Eq => value == Some(literal),
        NumberOp::Ne => value != Some(literal),
        NumberOp::Lt => value.is_some_and(|value| value < literal),
        NumberOp::Le => value.is_some_and(|value| value <= literal),
        NumberOp::Gt => value.is_some_and(|value| value > literal),
        NumberOp::Ge => value.is_some_and(|value| value >= literal),
    }
}
