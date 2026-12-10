//! The order of the labels inside a group PDF (labels/groups.md): a chain of sort keys, each a field
//! and a direction. The first key decides; each next one orders only the labels the keys before it
//! left tied. Labels still tied keep their reading position: nothing else is added to the chain.

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::orders::display_name;
use crate::record::OrderContent;
use crate::rules::FilterFields;
use crate::workflows::{Courier, courier_name};

/// A field the labels of a group can be sorted by: the filter language's fields, the orders of the
/// group with the same order content, and the order content itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortField {
    ContentOrders,
    OrderContent,
    TotalQuantity,
    DistinctItems,
    LineQuantity,
    Name,
    DisplayName,
    Variation,
    SellerSku,
    Courier,
    ShipBy,
    Account,
    Shop,
    Address,
    OrderId,
    TrackingId,
}

impl SortField {
    pub const ALL: [SortField; 16] = [
        SortField::ContentOrders,
        SortField::OrderContent,
        SortField::TotalQuantity,
        SortField::DistinctItems,
        SortField::LineQuantity,
        SortField::Name,
        SortField::DisplayName,
        SortField::Variation,
        SortField::SellerSku,
        SortField::Courier,
        SortField::ShipBy,
        SortField::Account,
        SortField::Shop,
        SortField::Address,
        SortField::OrderId,
        SortField::TrackingId,
    ];

    /// Its name in the files.
    pub fn as_str(self) -> &'static str {
        match self {
            SortField::ContentOrders => "content_orders",
            SortField::OrderContent => "order_content",
            SortField::TotalQuantity => "total_quantity",
            SortField::DistinctItems => "distinct_items",
            SortField::LineQuantity => "line_quantity",
            SortField::Name => "name",
            SortField::DisplayName => "display_name",
            SortField::Variation => "variation",
            SortField::SellerSku => "seller_sku",
            SortField::Courier => "courier",
            SortField::ShipBy => "ship_by",
            SortField::Account => "account",
            SortField::Shop => "shop",
            SortField::Address => "address",
            SortField::OrderId => "order_id",
            SortField::TrackingId => "tracking_id",
        }
    }
}

impl SortField {
    /// Its name on the screens and in the summary PDF, as the window's field list has it.
    pub fn label(self) -> &'static str {
        match self {
            SortField::ContentOrders => "Orders of the same content",
            SortField::OrderContent => "Order content",
            SortField::TotalQuantity => "Total quantity",
            SortField::DistinctItems => "Different items",
            SortField::LineQuantity => "Line quantity",
            SortField::Name => "Product name",
            SortField::DisplayName => "Display name",
            SortField::Variation => "Variation",
            SortField::SellerSku => "Seller SKU",
            SortField::Courier => "Courier",
            SortField::ShipBy => "Ship by",
            SortField::Account => "Account",
            SortField::Shop => "Shop",
            SortField::Address => "Address",
            SortField::OrderId => "Order ID",
            SortField::TrackingId => "Tracking ID",
        }
    }

    fn kind(self) -> FieldKind {
        match self {
            SortField::ContentOrders
            | SortField::TotalQuantity
            | SortField::DistinctItems
            | SortField::LineQuantity => FieldKind::Number,
            SortField::ShipBy => FieldKind::Time,
            _ => FieldKind::Text,
        }
    }
}

/// What a field holds, which names its directions.
#[derive(Clone, Copy)]
enum FieldKind {
    Number,
    Text,
    Time,
}

/// The words of `direction` for a field of `kind`, as the window says them.
fn direction_words(kind: FieldKind, direction: Direction) -> &'static str {
    match (kind, direction) {
        (FieldKind::Number, Direction::Ascending) => "Low to high",
        (FieldKind::Number, Direction::Descending) => "High to low",
        (FieldKind::Text, Direction::Ascending) => "A to Z",
        (FieldKind::Text, Direction::Descending) => "Z to A",
        (FieldKind::Time, Direction::Ascending) => "Earliest first",
        (FieldKind::Time, Direction::Descending) => "Latest first",
    }
}

/// The name of an order with no key, and the words between two keys of an order said in one line.
const READ_ORDER: &str = "Read order";
const THEN_BY: &str = "then by";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Ascending,
    Descending,
}

/// One link of a label order. The window reads it as `{ field, direction }`; the files as text,
/// `total_quantity desc`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortKey {
    pub field: SortField,
    pub direction: Direction,
}

impl SortKey {
    pub fn new(field: SortField, direction: Direction) -> SortKey {
        SortKey { field, direction }
    }

    /// The key in words: `Total quantity High to low`.
    pub fn words(&self) -> String {
        let field = self.field;
        format!(
            "{} {}",
            field.label(),
            direction_words(field.kind(), self.direction)
        )
    }
}

/// `field`, `field asc` or `field desc`, upper or lower case.
impl FromStr for SortKey {
    type Err = LabelOrderError;

    fn from_str(text: &str) -> Result<SortKey, LabelOrderError> {
        let mut words = text.split_whitespace();
        let field_word = words.next().unwrap_or_default().to_lowercase();
        let field = SortField::ALL
            .into_iter()
            .find(|field| field.as_str() == field_word)
            .ok_or_else(|| LabelOrderError::NotAField(field_word.clone()))?;
        let direction = match words.next().map(str::to_lowercase).as_deref() {
            None | Some("asc") => Direction::Ascending,
            Some("desc") => Direction::Descending,
            Some(other) => return Err(LabelOrderError::NotADirection(other.to_string())),
        };
        if let Some(extra) = words.next() {
            return Err(LabelOrderError::NotADirection(extra.to_string()));
        }
        Ok(SortKey { field, direction })
    }
}

impl fmt::Display for SortKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let direction = match self.direction {
            Direction::Ascending => "asc",
            Direction::Descending => "desc",
        };
        write!(f, "{} {direction}", self.field.as_str())
    }
}

/// The sort keys of a group's labels, each field once. None at all is the **read order**: the
/// labels print as they were read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<String>", into = "Vec<String>")]
pub struct LabelOrder(Vec<SortKey>);

impl LabelOrder {
    pub fn new(keys: Vec<SortKey>) -> Result<LabelOrder, LabelOrderError> {
        for (at, key) in keys.iter().enumerate() {
            if keys[..at].iter().any(|before| before.field == key.field) {
                return Err(LabelOrderError::Twice(key.field.as_str().to_string()));
            }
        }
        Ok(LabelOrder(keys))
    }

    /// The order of the texts `field desc`, as the files hold it.
    pub fn parse<S: AsRef<str>>(texts: &[S]) -> Result<LabelOrder, LabelOrderError> {
        let keys = texts
            .iter()
            .map(|text| text.as_ref().parse())
            .collect::<Result<_, _>>()?;
        LabelOrder::new(keys)
    }

    pub fn keys(&self) -> &[SortKey] {
        &self.0
    }

    pub fn texts(&self) -> Vec<String> {
        self.0.iter().map(SortKey::to_string).collect()
    }

    /// No key: the labels print as read.
    pub fn read() -> LabelOrder {
        LabelOrder(Vec::new())
    }

    pub fn is_read(&self) -> bool {
        self.0.is_empty()
    }

    /// The order of before v0.10, which a sort rule or a saved batch whose file holds no label
    /// order still prints in, until Check data writes it in: the orders of the same content, most
    /// first, then the order content A to Z.
    pub fn legacy() -> LabelOrder {
        LabelOrder(vec![
            SortKey::new(SortField::ContentOrders, Direction::Descending),
            SortKey::new(SortField::OrderContent, Direction::Ascending),
        ])
    }

    /// The order in one line, as the window says it: `Read order`, or `Total quantity High to
    /// low, then by Product name A to Z`.
    pub fn describe(&self) -> String {
        if self.is_read() {
            return READ_ORDER.to_string();
        }
        let keys: Vec<String> = self.0.iter().map(SortKey::words).collect();
        keys.join(&format!(", {THEN_BY} "))
    }

    /// What each key reads of `order`, for [`LabelOrder::compare`].
    pub fn values(&self, order: &Sortable<'_>, couriers: &[Courier]) -> SortValues {
        SortValues(
            self.0
                .iter()
                .map(|key| value(key.field, order, couriers))
                .collect(),
        )
    }

    /// How two orders compare by the keys alone; an order with no value for a key goes after those
    /// with one, in either direction.
    pub fn compare(&self, a: &SortValues, b: &SortValues) -> Ordering {
        self.0
            .iter()
            .zip(a.0.iter().zip(&b.0))
            .map(|(key, pair)| match pair {
                (Some(a), Some(b)) => match key.direction {
                    Direction::Ascending => a.cmp(b),
                    Direction::Descending => b.cmp(a),
                },
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            })
            .find(|ordering| ordering.is_ne())
            .unwrap_or(Ordering::Equal)
    }
}

impl TryFrom<Vec<String>> for LabelOrder {
    type Error = LabelOrderError;

    fn try_from(texts: Vec<String>) -> Result<LabelOrder, LabelOrderError> {
        LabelOrder::parse(&texts)
    }
}

impl From<LabelOrder> for Vec<String> {
    fn from(order: LabelOrder) -> Vec<String> {
        order.texts()
    }
}

/// Why a label order cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LabelOrderError {
    NotAField(String),
    NotADirection(String),
    Twice(String),
}

impl fmt::Display for LabelOrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LabelOrderError::NotAField(word) => {
                let fields: Vec<&str> = SortField::ALL.iter().map(|f| f.as_str()).collect();
                write!(
                    f,
                    "{word:?} is not a field labels sort by ({})",
                    fields.join(", ")
                )
            }
            LabelOrderError::NotADirection(word) => {
                write!(f, "{word:?}: a field is followed by asc or desc only")
            }
            LabelOrderError::Twice(field) => write!(f, "{field:?} is in the label order twice"),
        }
    }
}

impl std::error::Error for LabelOrderError {}

/// An order as the keys read it: its fields, its order content, and how many orders of its group
/// have that content.
pub struct Sortable<'a> {
    pub order: &'a dyn FilterFields,
    pub content: &'a OrderContent,
    pub content_orders: usize,
}

/// What each key of a label order read of one order.
pub struct SortValues(Vec<Option<Value>>);

/// One key's value. An item field holds one value per item, in the order content's order, and
/// compares item by item; text compares with upper and lower case the same. The order content
/// compares item by item, each by name, variation, quantity, then Seller SKU, as the files write
/// them: upper case before lower case.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Value {
    Number(i64),
    Numbers(Vec<i64>),
    Texts(Vec<String>),
    Date(Date),
    Content(OrderContent),
}

fn value(field: SortField, sortable: &Sortable<'_>, couriers: &[Courier]) -> Option<Value> {
    let items = &sortable.content.items;
    let order = sortable.order;
    match field {
        SortField::ContentOrders => Some(Value::Number(sortable.content_orders as i64)),
        SortField::OrderContent => Some(Value::Content(sortable.content.clone())),
        SortField::TotalQuantity => Some(Value::Number(
            items.iter().map(|item| i64::from(item.quantity)).sum(),
        )),
        SortField::DistinctItems => Some(Value::Number(items.len() as i64)),
        SortField::LineQuantity => Some(Value::Numbers(
            items.iter().map(|item| i64::from(item.quantity)).collect(),
        )),
        SortField::Name => texts(items.iter().map(|item| item.name.clone())),
        SortField::DisplayName => texts(
            items
                .iter()
                .map(|item| display_name(&item.name, &item.variant)),
        ),
        SortField::Variation => texts(items.iter().map(|item| item.variant.clone())),
        SortField::SellerSku => texts(
            items
                .iter()
                .map(|item| item.sku.clone().unwrap_or_default()),
        ),
        SortField::Courier => match order.courier() {
            "" => None,
            code => text(courier_name(couriers, code)),
        },
        SortField::ShipBy => order.ship_by().map(Value::Date),
        SortField::Account => text(order.account()),
        SortField::Shop => text(order.shop()),
        SortField::Address => text(&order.address()),
        SortField::OrderId => text(order.order_id()),
        SortField::TrackingId => text(order.tracking_id()),
    }
}

fn text(value: &str) -> Option<Value> {
    texts(std::iter::once(value.to_string()))
}

/// None when every text is empty.
fn texts(values: impl Iterator<Item = String>) -> Option<Value> {
    let texts: Vec<String> = values.map(|text| text.trim().to_lowercase()).collect();
    texts
        .iter()
        .any(|text| !text.is_empty())
        .then_some(Value::Texts(texts))
}
