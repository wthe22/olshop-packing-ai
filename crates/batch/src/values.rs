//! The saved values of a date that open but do not make sense (Check data, `ui/check-data.md`):
//! text with stray spaces, a courier the rules do not name, a shop no account lists, an order
//! without items or with an item of no quantity, pages outside their label PDF, a weight of 0 g.
//! The labels read again put right what they give; the rest is only named.

use packing_engine::accounts::Account;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::record::{BatchSaved, SavedOrder, Weight};
use packing_engine::workflows::Courier;
use packing_store::Day;

use crate::differences::Field;

/// One saved value that does not make sense.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub batch: BatchId,
    pub order_id: OrderId,
    pub kind: ProblemKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProblemKind {
    /// Spaces at an end, two together, or a tab or line break; a tracking ID with any space.
    Spaces {
        field: Field,
        value: String,
    },
    /// A courier code the rules do not name.
    UnknownCourier {
        code: String,
    },
    /// A shop no account lists.
    NoAccount {
        shop: String,
    },
    NoItems,
    /// An item of quantity 0, by its product name.
    NoQuantity {
        product: String,
    },
    /// Its pages are not in its label PDF.
    Pages {
        start: u16,
        end: u16,
    },
    NoWeight,
}

/// Every problem of the date's live batches, batch by batch, order by order.
pub fn value_problems(day: &Day, couriers: &[Courier], accounts: &[Account]) -> Vec<Problem> {
    let mut found = Vec::new();
    for (&batch, live) in &day.live {
        for order in &live.saved.orders {
            let mut push = |kind| {
                found.push(Problem {
                    batch,
                    order_id: order.order_id.clone(),
                    kind,
                })
            };
            for kind in order_problems(&live.saved, order, couriers, accounts) {
                push(kind);
            }
        }
    }
    found
}

fn order_problems(
    saved: &BatchSaved,
    order: &SavedOrder,
    couriers: &[Courier],
    accounts: &[Account],
) -> Vec<ProblemKind> {
    let mut found = Vec::new();
    let mut text = |field: Field, value: Option<&str>| {
        if let Some(value) = value.filter(|value| stray_spaces(field, value)) {
            found.push(ProblemKind::Spaces {
                field,
                value: value.to_string(),
            });
        }
    };
    text(
        Field::TrackingId,
        order.tracking_id.as_ref().map(|id| id.as_str()),
    );
    text(Field::Shop, order.shop.as_deref());
    text(Field::Province, order.area.province.as_deref());
    text(Field::City, order.area.city.as_deref());
    text(Field::District, order.area.district.as_deref());
    let items = saved
        .contents
        .get(usize::from(order.content))
        .map_or(&[][..], |content| &content.items[..]);
    for item in items {
        text(Field::Product, Some(&item.name));
        text(Field::Variant, Some(&item.variant));
        text(Field::Sku, item.sku.as_deref());
    }
    if let Some(code) = &order.courier
        && !couriers.iter().any(|courier| courier.code == *code)
    {
        found.push(ProblemKind::UnknownCourier {
            code: code.as_str().to_string(),
        });
    }
    if let Some(shop) = &order.shop
        && !accounts.iter().any(|account| account.shops.contains(shop))
    {
        found.push(ProblemKind::NoAccount { shop: shop.clone() });
    }
    if items.is_empty() {
        found.push(ProblemKind::NoItems);
    }
    for item in items.iter().filter(|item| item.quantity == 0) {
        found.push(ProblemKind::NoQuantity {
            product: item.name.clone(),
        });
    }
    let pages = saved
        .inputs
        .iter()
        .find(|input| input.pdf == order.pdf)
        .map(|input| input.page_count);
    let (start, end) = (order.page_start, order.page_end);
    if start == 0 || start > end || pages.is_none_or(|pages| end > pages) {
        found.push(ProblemKind::Pages { start, end });
    }
    if order.weight == Weight::Grams(0) {
        found.push(ProblemKind::NoWeight);
    }
    found
}

/// Whether a saved text has spaces it should not: at an end, two together, a tab or a line break;
/// a tracking ID has none at all.
fn stray_spaces(field: Field, value: &str) -> bool {
    if field == Field::TrackingId {
        return value.chars().any(char::is_whitespace);
    }
    value.trim() != value || value.contains("  ") || value.contains(['\t', '\n', '\r'])
}

#[cfg(test)]
mod tests {
    use super::*;
    use packing_engine::ids::CourierCode;

    #[test]
    fn each_value_that_does_not_make_sense_is_named() {
        let mut saved = testkit::batch(1, Vec::new());
        saved.contents[1].items[0].variant = "Hitam  Besar".into();
        saved.contents[1].items[0].quantity = 0;
        saved.orders[0].area.city = Some("Kota Bandung ".into());
        saved.orders[1].courier = Some(CourierCode::new("zzz"));
        saved.orders[1].page_end = 9;
        saved.orders[2].weight = Weight::Grams(0);
        let couriers: Vec<Courier> = saved.orders[0]
            .courier
            .iter()
            .map(|code| Courier {
                code: code.clone(),
                name: "J&T Express".into(),
            })
            .collect();
        let shops: Vec<String> = saved.orders.iter().filter_map(|o| o.shop.clone()).collect();
        let accounts = [Account {
            name: "Toko".into(),
            shops,
        }];
        let kinds: Vec<ProblemKind> = saved
            .orders
            .iter()
            .flat_map(|order| order_problems(&saved, order, &couriers, &accounts))
            .collect();
        assert_eq!(
            kinds,
            [
                ProblemKind::Spaces {
                    field: Field::City,
                    value: "Kota Bandung ".into()
                },
                ProblemKind::UnknownCourier { code: "zzz".into() },
                ProblemKind::Pages { start: 3, end: 9 },
                ProblemKind::Spaces {
                    field: Field::Variant,
                    value: "Hitam  Besar".into()
                },
                ProblemKind::NoQuantity {
                    product: "Spion Beat".into()
                },
                ProblemKind::NoWeight,
            ]
        );
    }

    #[test]
    fn a_tracking_id_has_no_space_and_a_text_none_astray() {
        assert!(stray_spaces(Field::TrackingId, "JY00 01"));
        assert!(!stray_spaces(Field::Variant, "Hitam Besar"));
        assert!(stray_spaces(Field::Product, " Sepatu"));
        assert!(stray_spaces(Field::Product, "Sepatu\nStandar"));
    }
}
