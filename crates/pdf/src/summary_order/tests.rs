use super::{ContentKey, Direction, PickKey, Sort, SummaryOrder};
use crate::summary_view::{ContentRow, ItemLine, Part, Pick, SummaryView};

fn view() -> SummaryView {
    let content = |number: &str, items: &[(&str, u16)], orders| ContentRow {
        number: number.to_string(),
        items: items
            .iter()
            .map(|&(name, quantity)| ItemLine::new(name, "", None, quantity))
            .collect(),
        orders,
    };
    let pick = |units, name: &str, variant: &str| Pick {
        units,
        name: name.to_string(),
        variant: variant.to_string(),
        sku: None,
    };
    SummaryView {
        title: String::new(),
        counts: String::new(),
        totals: Default::default(),
        parts: vec![
            Part::Contents {
                heading: "A  Sepatu".to_string(),
                right: String::new(),
                label_order: None,
                rows: vec![
                    content("A-1", &[("Spion Beat", 1)], 2),
                    content("A-2", &[("jok Kulit", 1)], 5),
                    content("A-3", &[("Kaca Spion", 2)], 2),
                ],
            },
            Part::Picks {
                heading: String::new(),
                rows: vec![
                    pick(3, "Jok Kulit", ""),
                    pick(2, "Jok Kulit", "Hitam"),
                    pick(1, "kaca Spion", ""),
                    pick(3, "Spion Beat", ""),
                ],
            },
        ],
        shares: false,
    }
}

fn numbers(view: &SummaryView) -> Vec<&str> {
    match &view.parts[0] {
        Part::Contents { rows, .. } => rows.iter().map(|row| row.number.as_str()).collect(),
        _ => unreachable!(),
    }
}

fn items(view: &SummaryView) -> Vec<String> {
    match &view.parts[1] {
        Part::Picks { rows, .. } => rows
            .iter()
            .map(|pick| format!("{} {}", pick.name, pick.variant).trim().to_string())
            .collect(),
        _ => unreachable!(),
    }
}

#[test]
fn the_default_order_is_the_pdfs_own() {
    let sorted = view().sorted(SummaryOrder::default());
    assert_eq!(sorted, view());
}

#[test]
fn contents_sort_by_number_items_or_orders_keeping_their_numbers() {
    let by = |key, direction| {
        let order = SummaryOrder {
            contents: Sort { key, direction },
            ..SummaryOrder::default()
        };
        let sorted = view().sorted(order);
        numbers(&sorted)
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let table = [
        (
            ContentKey::Number,
            Direction::Descending,
            ["A-3", "A-2", "A-1"],
        ),
        (
            ContentKey::Items,
            Direction::Ascending,
            ["A-2", "A-3", "A-1"],
        ),
        (
            ContentKey::Items,
            Direction::Descending,
            ["A-1", "A-3", "A-2"],
        ),
        (
            ContentKey::Orders,
            Direction::Ascending,
            ["A-1", "A-3", "A-2"],
        ),
        (
            ContentKey::Orders,
            Direction::Descending,
            ["A-2", "A-1", "A-3"],
        ),
    ];
    for (key, direction, want) in table {
        assert_eq!(by(key, direction), want, "{key:?} {direction:?}");
    }
}

#[test]
fn picks_sort_by_units_or_item_ties_in_printing_order() {
    let by = |key, direction| {
        let order = SummaryOrder {
            picks: Sort { key, direction },
            ..SummaryOrder::default()
        };
        items(&view().sorted(order))
    };
    let table = [
        (
            PickKey::Item,
            Direction::Descending,
            ["Spion Beat", "kaca Spion", "Jok Kulit Hitam", "Jok Kulit"],
        ),
        (
            PickKey::Units,
            Direction::Ascending,
            ["kaca Spion", "Jok Kulit Hitam", "Jok Kulit", "Spion Beat"],
        ),
        (
            PickKey::Units,
            Direction::Descending,
            ["Jok Kulit", "Spion Beat", "Jok Kulit Hitam", "kaca Spion"],
        ),
    ];
    for (key, direction, want) in table {
        assert_eq!(by(key, direction), want, "{key:?} {direction:?}");
    }
}

#[test]
fn an_order_is_read_from_the_screens_words() {
    let order: SummaryOrder = serde_json::from_str(
        r#"{"picks":{"key":"units","direction":"descending"},"contents":{"key":"items","direction":"ascending"}}"#,
    )
    .unwrap();
    assert_eq!(
        order.picks,
        Sort {
            key: PickKey::Units,
            direction: Direction::Descending
        }
    );
    assert_eq!(order.contents.key, ContentKey::Items);
}
