//! The condition types: the tree a condition text parses into, the two operator sets and the
//! fields a filter may name.

/// A text comparison operator (`contains` | `equals` | `starts_with`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextOp {
    Contains,
    Equals,
    StartsWith,
}

impl TextOp {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            TextOp::Contains => "contains",
            TextOp::Equals => "equals",
            TextOp::StartsWith => "starts_with",
        }
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        match text {
            "contains" => Some(TextOp::Contains),
            "equals" => Some(TextOp::Equals),
            "starts_with" => Some(TextOp::StartsWith),
            _ => None,
        }
    }
}

/// The operator of a text field with no value: `courier is_empty`.
pub const IS_EMPTY: &str = "is_empty";

/// A number or date comparison operator (`=` | `!=` | `<` | `<=` | `>` | `>=`).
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
    pub(super) fn as_str(self) -> &'static str {
        match self {
            NumberOp::Eq => "=",
            NumberOp::Ne => "!=",
            NumberOp::Lt => "<",
            NumberOp::Le => "<=",
            NumberOp::Gt => ">",
            NumberOp::Ge => ">=",
        }
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        match text {
            "=" => Some(NumberOp::Eq),
            "!=" => Some(NumberOp::Ne),
            "<" => Some(NumberOp::Lt),
            "<=" => Some(NumberOp::Le),
            ">" => Some(NumberOp::Gt),
            ">=" => Some(NumberOp::Ge),
            _ => None,
        }
    }
}

/// Parsed condition (AST root). `field` names are stored lowercased; a text value
/// keeps its original characters (only string escapes are resolved).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    Text {
        field: String,
        op: TextOp,
        value: String,
    },
    Number {
        field: String,
        op: NumberOp,
        value: i64,
    },
    /// `field is_empty`: a text field with no value (spaces count as none).
    Empty {
        field: String,
    },
    /// `value` is a date, `YYYY-MM-DD`.
    Time {
        field: String,
        op: NumberOp,
        value: String,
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
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FieldType {
    Text,
    Number,
    Date,
}

/// The fields a filter may name (conditions.md, *Fields*).
const FIELDS: [(&str, FieldType); 14] = [
    ("name", FieldType::Text),
    ("display_name", FieldType::Text),
    ("variation", FieldType::Text),
    ("seller_sku", FieldType::Text),
    ("line_quantity", FieldType::Number),
    ("total_quantity", FieldType::Number),
    ("distinct_items", FieldType::Number),
    ("courier", FieldType::Text),
    ("order_id", FieldType::Text),
    ("tracking_id", FieldType::Text),
    ("account", FieldType::Text),
    ("shop", FieldType::Text),
    ("address", FieldType::Text),
    ("ship_by", FieldType::Date),
];

pub(super) fn field_type(field: &str) -> Option<FieldType> {
    (FIELDS.iter())
        .find(|(name, _)| *name == field)
        .map(|(_, kind)| *kind)
}
