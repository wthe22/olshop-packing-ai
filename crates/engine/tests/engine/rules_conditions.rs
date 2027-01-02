//! `testdata/conditions.json`: every case through the filter's parser, printer and evaluator; and how
//! an item's name is shown.

use std::collections::BTreeMap;
use std::fs;

use jiff::civil::Date;
use packing_engine::ids::OrderId;
use packing_engine::names::NameSeparators;
use packing_engine::orders::shown_variation;
use packing_engine::rules::{
    FilterFields, FilterLine, evaluate_filter, format_condition, parse_filter,
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    #[serde(rename = "about")]
    _about: String,
    orders: BTreeMap<String, Order>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Order {
    order_id: String,
    #[serde(default)]
    other_order_ids: Vec<OrderId>,
    tracking_id: String,
    courier: String,
    ship_by: Option<Date>,
    lines: Vec<Line>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    name: String,
    variation: String,
    seller_sku: String,
    quantity: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, untagged)]
enum Case {
    Refused {
        text: String,
        error: String,
    },
    Read {
        text: String,
        canonical: String,
        values: BTreeMap<String, bool>,
    },
}

impl FilterFields for Order {
    fn lines(&self) -> Vec<FilterLine<'_>> {
        (self.lines.iter())
            .map(|line| FilterLine {
                name: &line.name,
                variation: &line.variation,
                seller_sku: &line.seller_sku,
                quantity: line.quantity,
            })
            .collect()
    }

    fn courier(&self) -> &str {
        &self.courier
    }

    fn order_id(&self) -> &str {
        &self.order_id
    }

    fn other_order_ids(&self) -> &[OrderId] {
        &self.other_order_ids
    }

    fn tracking_id(&self) -> &str {
        &self.tracking_id
    }

    fn ship_by(&self) -> Option<Date> {
        self.ship_by
    }

    fn account(&self) -> &str {
        ""
    }

    fn shop(&self) -> &str {
        ""
    }

    fn address(&self) -> String {
        String::new()
    }
}

#[test]
fn every_case_parses_prints_and_matches_as_written() {
    let text = fs::read_to_string(testkit::testdata("conditions.json")).unwrap();
    let Fixture { orders, cases, .. } = serde_json::from_str(&text).unwrap();
    let couriers = testkit::bundled_workflows().couriers;
    for case in cases {
        match case {
            Case::Refused { text, error } => {
                let refused = parse_filter(&text).expect_err(&text);
                assert_eq!(refused.to_string(), error, "{text:?}");
            }
            Case::Read {
                text,
                canonical,
                values,
            } => {
                let filter = parse_filter(&text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
                assert_eq!(format_condition(&filter), canonical, "{text:?}");
                assert_eq!(parse_filter(&canonical).unwrap(), filter, "{text:?}");
                for (id, matches) in values {
                    let found = evaluate_filter(&filter, &orders[&id], testkit::names(&couriers));
                    assert_eq!(found, matches, "{text:?} on {id}");
                }
            }
        }
    }
}

#[test]
fn a_display_name_cuts_at_the_first_separator_and_appends_a_variation() {
    let separators = NameSeparators::default();
    let cases = [
        ("Spion Beat | Kaca Spion Motor", "", "Spion Beat"),
        (
            "Spion Beat | Kaca Spion Motor",
            "honda",
            "Spion Beat — honda",
        ),
        ("Sepatu", "Default", "Sepatu"),
        ("Baut 1/2|3/4 / Mur", "", "Baut 1/2|3/4 / Mur"),
    ];
    for (name, variation, expected) in cases {
        assert_eq!(separators.display_name(name, variation), expected);
    }

    let two = NameSeparators::new(vec![" | ".into(), " / ".into()]).unwrap();
    assert_eq!(two.short_name("Baut 1/2 / Mur | Set"), "Baut 1/2");
    assert_eq!(two.short_name("Baut 1/2 | Mur / Set"), "Baut 1/2");
    let none = NameSeparators::new(Vec::new()).unwrap();
    assert_eq!(none.short_name(" Spion Beat | Kaca "), "Spion Beat | Kaca");
    assert_eq!(NameSeparators::new(vec![" | ".into(), " ".into()]), None);

    assert_eq!(shown_variation(" honda "), "honda");
    assert_eq!(shown_variation("Default"), "");
}
