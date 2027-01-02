//! The condition types: the tree a filter's text parses into, its operators, and the fields a filter
//! may name.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

/// A comparison of a text field: `==`, `!=`, and the methods `.contains("…")` and `.starts_with("…")`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextOp {
    Equal,
    NotEqual,
    Contains,
    StartsWith,
}

impl TextOp {
    const ALL: [TextOp; 4] = [
        TextOp::Equal,
        TextOp::NotEqual,
        TextOp::Contains,
        TextOp::StartsWith,
    ];

    pub(super) fn as_str(self) -> &'static str {
        match self {
            TextOp::Equal => "==",
            TextOp::NotEqual => "!=",
            TextOp::Contains => "contains",
            TextOp::StartsWith => "starts_with",
        }
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|op| op.as_str() == text)
    }

    /// Whether it is written after a dot, its value in brackets.
    pub(super) fn is_method(self) -> bool {
        matches!(self, TextOp::Contains | TextOp::StartsWith)
    }
}

/// A comparison of a number or date field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl NumberOp {
    const ALL: [NumberOp; 6] = [
        NumberOp::Eq,
        NumberOp::Ne,
        NumberOp::Lt,
        NumberOp::Le,
        NumberOp::Gt,
        NumberOp::Ge,
    ];

    pub(super) fn as_str(self) -> &'static str {
        match self {
            NumberOp::Eq => "==",
            NumberOp::Ne => "!=",
            NumberOp::Lt => "<",
            NumberOp::Le => "<=",
            NumberOp::Gt => ">",
            NumberOp::Ge => ">=",
        }
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|op| op.as_str() == text)
    }
}

/// How many of an order's items pass: `items.all( … )` or `items.any( … )`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quantifier {
    All,
    Any,
}

impl Quantifier {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Quantifier::All => "all",
            Quantifier::Any => "any",
        }
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        [Quantifier::All, Quantifier::Any]
            .into_iter()
            .find(|one| one.as_str() == text)
    }
}

/// A filter as parsed. A text value keeps its characters as typed (only string escapes are
/// resolved).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    Text {
        field: Field,
        op: TextOp,
        value: String,
    },
    Number {
        field: Field,
        op: NumberOp,
        value: i64,
    },
    Date {
        field: Field,
        op: NumberOp,
        value: Date,
    },
    /// What the items of the order pass; `inner` names item fields only, each about the same item.
    Items {
        quantifier: Quantifier,
        inner: Box<Condition>,
    },
    Not(Box<Condition>),
    /// Flattened: no direct `And` child.
    And(Vec<Condition>),
    /// Flattened: no direct `Or` child.
    Or(Vec<Condition>),
}

impl Condition {
    pub(super) fn precedence(&self) -> u8 {
        match self {
            Condition::Or(_) => 1,
            Condition::And(_) => 2,
            Condition::Not(_) => 3,
            _ => 4,
        }
    }

    /// `operands` joined by `and`, those of an operand that is an `and` taken out of it; a single
    /// one is itself.
    pub(super) fn all_of(operands: Vec<Condition>) -> Condition {
        let mut flat = Vec::new();
        for operand in operands {
            match operand {
                Condition::And(inner) => flat.extend(inner),
                other => flat.push(other),
            }
        }
        match flat.len() {
            1 => flat.remove(0),
            _ => Condition::And(flat),
        }
    }

    /// The same, joined by `or`.
    pub(super) fn any_of(operands: Vec<Condition>) -> Condition {
        let mut flat = Vec::new();
        for operand in operands {
            match operand {
                Condition::Or(inner) => flat.extend(inner),
                other => flat.push(other),
            }
        }
        match flat.len() {
            1 => flat.remove(0),
            _ => Condition::Or(flat),
        }
    }
}

/// A field a filter may name (conditions.md, *Fields*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Courier,
    OrderId,
    TrackingId,
    Account,
    Shop,
    Address,
    ShipBy,
    TotalQuantity,
    DistinctItems,
    Name,
    DisplayName,
    Variant,
    Sku,
    Quantity,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FieldKind {
    Text,
    Number,
    Date,
}

/// What a field is read from: the order, or one of its items.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope {
    Order,
    Item,
}

struct FieldEntry {
    field: Field,
    name: &'static str,
    kind: FieldKind,
    scope: Scope,
}

const fn entry(field: Field, name: &'static str, kind: FieldKind, scope: Scope) -> FieldEntry {
    FieldEntry {
        field,
        name,
        kind,
        scope,
    }
}

const FIELDS: [FieldEntry; 14] = [
    entry(Field::Courier, "courier", FieldKind::Text, Scope::Order),
    entry(Field::OrderId, "order_id", FieldKind::Text, Scope::Order),
    entry(
        Field::TrackingId,
        "tracking_id",
        FieldKind::Text,
        Scope::Order,
    ),
    entry(Field::Account, "account", FieldKind::Text, Scope::Order),
    entry(Field::Shop, "shop", FieldKind::Text, Scope::Order),
    entry(Field::Address, "address", FieldKind::Text, Scope::Order),
    entry(Field::ShipBy, "ship_by", FieldKind::Date, Scope::Order),
    entry(
        Field::TotalQuantity,
        "total_quantity",
        FieldKind::Number,
        Scope::Order,
    ),
    entry(
        Field::DistinctItems,
        "distinct_items",
        FieldKind::Number,
        Scope::Order,
    ),
    entry(Field::Name, "name", FieldKind::Text, Scope::Item),
    entry(
        Field::DisplayName,
        "display_name",
        FieldKind::Text,
        Scope::Item,
    ),
    entry(Field::Variant, "variant", FieldKind::Text, Scope::Item),
    entry(Field::Sku, "sku", FieldKind::Text, Scope::Item),
    entry(Field::Quantity, "quantity", FieldKind::Number, Scope::Item),
];

impl Field {
    /// The field named `name`, in lower case.
    pub(super) fn named(name: &str) -> Option<Field> {
        (FIELDS.iter())
            .find(|entry| entry.name == name)
            .map(|entry| entry.field)
    }

    fn entry(self) -> &'static FieldEntry {
        (FIELDS.iter())
            .find(|entry| entry.field == self)
            .expect("every field has its entry")
    }

    pub(super) fn as_str(self) -> &'static str {
        self.entry().name
    }

    pub(super) fn kind(self) -> FieldKind {
        self.entry().kind
    }

    pub(super) fn scope(self) -> Scope {
        self.entry().scope
    }
}
