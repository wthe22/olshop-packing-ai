//! What reading a date's labels again changes (Check data, `ui/check-data.md`): each field of a
//! saved order that its label, read again, gives otherwise, the Order ID included.

use packing_engine::ids::{BatchId, OrderId};
use packing_engine::names::NameSeparators;
use packing_engine::record::{BatchSaved, OrderContent, SavedOrder, Weight};

use crate::pairing::Pairing;

/// One field of an order that its label, read again, gives otherwise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub batch: BatchId,
    /// As saved.
    pub order_id: OrderId,
    pub field: Field,
    /// As saved; none: empty.
    pub saved: Option<String>,
    /// As the label reads now; none: empty.
    pub label: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    OrderId,
    OtherOrderIds,
    TrackingId,
    /// The courier's code.
    Courier,
    Shop,
    Province,
    City,
    District,
    /// In grams.
    Weight,
    TotalQuantity,
    ShipBy,
    /// An item's product name.
    Product,
    Variant,
    Sku,
    Quantity,
    /// The items, when the label lists another number of them.
    Items,
}

/// The fields of `batch` that differ between `saved` and `read` (the same batch read again), order
/// by order, each paired by its page. An order the read does not give is named by its page
/// ([`Pairing::pages`]).
pub(crate) fn differences(
    batch: BatchId,
    saved: &BatchSaved,
    read: &BatchSaved,
    separators: &NameSeparators,
) -> Vec<Difference> {
    let mut found = Vec::new();
    let pairing = Pairing { saved, read };
    for order in &saved.orders {
        let Some(again) = pairing.of(order) else {
            continue;
        };
        let differ = order_differences(Whole::of(saved, order), Whole::of(read, again), separators);
        found.extend(differ.into_iter().map(|(field, saved, label)| Difference {
            batch,
            order_id: order.order_id.clone(),
            field,
            saved,
            label,
        }));
    }
    found
}

/// An order of a batch, with its content.
#[derive(Clone, Copy)]
struct Whole<'a> {
    order: &'a SavedOrder,
    content: Option<&'a OrderContent>,
}

impl<'a> Whole<'a> {
    fn of(batch: &'a BatchSaved, order: &'a SavedOrder) -> Self {
        Self {
            order,
            content: batch.contents.get(usize::from(order.content)),
        }
    }
}

/// Each field of one order that differs: (field, as saved, as read again).
fn order_differences(
    saved: Whole<'_>,
    read: Whole<'_>,
    separators: &NameSeparators,
) -> Vec<(Field, Option<String>, Option<String>)> {
    let mut found = Vec::new();
    let mut add = |field, saved: Option<String>, label: Option<String>| {
        if saved != label {
            found.push((field, saved, label));
        }
    };
    for (field, of) in FIELDS {
        add(field, of(saved.order), of(read.order));
    }
    if let (Some(saved), Some(read)) = (saved.content, read.content) {
        item_differences(saved, read, separators, &mut add);
    }
    found
}

type Of = fn(&SavedOrder) -> Option<String>;

/// The order's own fields, each as text.
const FIELDS: [(Field, Of); 11] = [
    (Field::OrderId, |o| Some(o.order_id.to_string())),
    (Field::OtherOrderIds, |o| o.other_ids.joined(", ")),
    (Field::TrackingId, |o| text(&o.tracking_id)),
    (Field::Courier, |o| text(&o.courier)),
    (Field::Shop, |o| o.shop.clone()),
    (Field::Province, |o| o.area.province.clone()),
    (Field::City, |o| o.area.city.clone()),
    (Field::District, |o| o.area.district.clone()),
    (Field::Weight, |o| match o.weight {
        Weight::Grams(grams) => Some(grams.to_string()),
        Weight::NotPrinted => None,
    }),
    (Field::TotalQuantity, |o| text(&o.total_quantity)),
    (Field::ShipBy, |o| text(&o.ship_by_date)),
];

fn text<T: ToString>(value: &Option<T>) -> Option<String> {
    value.as_ref().map(ToString::to_string)
}

/// Item by item when both list as many (each list is sorted by name, variant and quantity);
/// otherwise the two lists whole.
fn item_differences(
    saved: &OrderContent,
    label: &OrderContent,
    separators: &NameSeparators,
    add: &mut impl FnMut(Field, Option<String>, Option<String>),
) {
    if saved.items.len() != label.items.len() {
        add(
            Field::Items,
            Some(saved.text(separators)),
            Some(label.text(separators)),
        );
        return;
    }
    let filled = |text: &str| (!text.is_empty()).then(|| text.to_string());
    for (saved, label) in saved.items.iter().zip(&label.items) {
        add(Field::Product, filled(&saved.name), filled(&label.name));
        add(
            Field::Variant,
            filled(&saved.variant),
            filled(&label.variant),
        );
        add(Field::Sku, saved.sku.clone(), label.sku.clone());
        add(
            Field::Quantity,
            Some(saved.quantity.to_string()),
            Some(label.quantity.to_string()),
        );
    }
}

#[cfg(test)]
mod tests {
    use packing_engine::ids::{OrderId, PdfId};
    use packing_engine::names::NameSeparators;
    use packing_engine::record::{Area, ItemPick, OrderContent, OtherOrderIds, SavedOrder, Weight};

    use super::{Field, Whole, order_differences};

    fn order(weight: Weight) -> SavedOrder {
        SavedOrder {
            order_id: OrderId::new("580000000000000001"),
            other_ids: OtherOrderIds::default(),
            tracking_id: None,
            courier: None,
            shop: Some("Toko Contoh".to_string()),
            content: 0,
            total_quantity: None,
            ship_by_date: None,
            area: Area::default(),
            weight,
            pdf: PdfId::FIRST,
            page_start: 1,
            page_end: 1,
            group: "A".to_string(),
        }
    }

    fn content(variants: &[&str]) -> OrderContent {
        OrderContent {
            items: variants
                .iter()
                .map(|variant| ItemPick {
                    name: "Spion Motor".to_string(),
                    variant: variant.to_string(),
                    quantity: 1,
                    sku: None,
                })
                .collect(),
        }
    }

    fn whole<'a>(order: &'a SavedOrder, content: &'a OrderContent) -> Whole<'a> {
        let content = Some(content);
        Whole { order, content }
    }

    #[test]
    fn a_field_and_an_item_that_differ_are_named_with_both_values() {
        let (saved, read) = (order(Weight::NotPrinted), order(Weight::Grams(450)));
        let (one, fixed) = (content(&["Chrome,Yamah a"]), content(&["Chrome,Yamaha"]));
        assert_eq!(
            order_differences(
                whole(&saved, &one),
                whole(&read, &fixed),
                &NameSeparators::default()
            ),
            vec![
                (Field::Weight, None, Some("450".to_string())),
                (
                    Field::Variant,
                    Some("Chrome,Yamah a".to_string()),
                    Some("Chrome,Yamaha".to_string())
                ),
            ]
        );
        assert!(
            order_differences(
                whole(&saved, &one),
                whole(&saved, &one),
                &NameSeparators::default()
            )
            .is_empty()
        );
    }

    #[test]
    fn another_number_of_items_names_the_lists() {
        let saved = order(Weight::NotPrinted);
        let (one, two) = (content(&["Hitam"]), content(&["Hitam", "Merah"]));
        let found = order_differences(
            whole(&saved, &one),
            whole(&saved, &two),
            &NameSeparators::default(),
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, Field::Items);
    }
}
