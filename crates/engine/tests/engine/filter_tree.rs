//! The boxes of a filter: text → boxes → text gives the printer's form, a row on an item's field
//! asks for one item that passes, nested boxes of one kind merge, and the filter grammar decides
//! what a box may hold.

use packing_engine::rules::{
    Group, GroupKind, Node, Quantifier, Row, RowValue, Tree, filter_to_tree, tree_to_filter,
};

#[test]
fn a_filter_goes_to_boxes_and_back() {
    for (text, back) in [
        ("courier == \"jnt\"", None),
        ("courier != \"jnt\"", None),
        ("courier == \"\" or tracking_id != \"\"", None),
        ("total_quantity >= 2 and distinct_items != 1", None),
        ("not total_quantity != 2", None),
        ("ship_by < \"2026-10-07\"", None),
        (
            "not (shop.contains(\"a\") or shop.starts_with(\"b\"))",
            None,
        ),
        ("not not account.contains(\"a\")", None),
        ("items.any(name.contains(\"sepatu\"))", None),
        ("not items.any(variant == \"hitam\")", None),
        ("items.all(name.contains(\"sepatu\"))", None),
        ("items.any(variant != \"hitam\")", None),
        ("items.any(not name.contains(\"a\"))", None),
        (
            "not items.any(name.contains(\"a\") and quantity != 2)",
            None,
        ),
        (
            "items.any(name.contains(\"spion\") or name.contains(\"knalpot\"))",
            None,
        ),
        (
            "items.all(name.contains(\"sepatu\") and (variant == \"\" or variant.contains(\"hitam\")))",
            None,
        ),
        (
            "account == \"Toko Alfa\" and items.all(not (sku == \"a\" and sku != \"b\")) or \
             account == \"Toko Beta\" and items.any(not not quantity > 1)",
            None,
        ),
        // A row's **not** is `!=` of a text that equals, however it was typed.
        ("not courier == \"jnt\"", Some("courier != \"jnt\"")),
        ("not courier != \"jnt\"", Some("courier == \"jnt\"")),
        (
            "items.all(not variant == \"a\")",
            Some("items.all(variant != \"a\")"),
        ),
        // Brackets around one kind go.
        (
            "shop == \"a\" and (shop == \"b\" and shop == \"c\")",
            Some("shop == \"a\" and shop == \"b\" and shop == \"c\""),
        ),
    ] {
        let tree = filter_to_tree(text).unwrap_or_else(|error| panic!("{text}: {error}"));
        assert_eq!(tree.root.items, None, "{text}");
        assert_eq!(tree_to_filter(&tree).unwrap(), back.unwrap_or(text));
    }
}

fn row(field: &str, operator: &str, value: RowValue) -> Row {
    Row {
        not: false,
        field: field.into(),
        operator: operator.into(),
        value,
    }
}

fn text_row(field: &str, operator: &str, value: &str) -> Row {
    row(field, operator, RowValue::Text(value.into()))
}

fn plain(children: Vec<Node>) -> Group {
    Group {
        kind: GroupKind::All,
        not: false,
        items: None,
        children,
    }
}

fn items(quantifier: Quantifier, children: Vec<Node>) -> Group {
    Group {
        items: Some(quantifier),
        ..plain(children)
    }
}

/// A row on its own, a row of an items box, and what the window gets of them.
#[test]
fn a_row_on_an_items_field_is_any_item_unless_a_box_says_which() {
    let name = Node::Row(text_row("name", "contains", "sepatu"));
    let other_variant = Node::Row(Row {
        not: true,
        ..text_row("variant", "==", "hitam")
    });
    let cases = [
        (
            "items.any(name.contains(\"sepatu\"))",
            plain(vec![name.clone()]),
        ),
        (
            "not items.any(variant == \"hitam\")",
            plain(vec![other_variant.clone()]),
        ),
        (
            "items.any(variant != \"hitam\")",
            plain(vec![Node::Group(items(
                Quantifier::Any,
                vec![other_variant.clone()],
            ))]),
        ),
        (
            "items.all(name.contains(\"sepatu\") and variant != \"hitam\") and total_quantity == 1",
            plain(vec![
                Node::Group(items(Quantifier::All, vec![name, other_variant])),
                Node::Row(row("total_quantity", "==", RowValue::Number(1))),
            ]),
        ),
    ];
    for (text, root) in cases {
        assert_eq!(filter_to_tree(text).unwrap(), Tree { root: root.clone() });
        assert_eq!(tree_to_filter(&Tree { root }).unwrap(), text);
    }

    let sent = serde_json::to_value(filter_to_tree("items.all(quantity == 1)").unwrap()).unwrap();
    assert_eq!(
        sent,
        serde_json::json!({ "root": {
            "kind": "all", "not": false, "items": null,
            "children": [{ "Group": {
                "kind": "all", "not": false, "items": "all",
                "children": [{ "Row": {
                    "not": false, "field": "quantity", "operator": "==", "value": { "number": 1 }
                } }]
            } }]
        } })
    );
}

#[test]
fn boxes_that_are_no_filter_say_what_to_do() {
    let name = || Node::Row(text_row("name", "contains", "a"));
    let cases = [
        (plain(vec![]), "Add a condition."),
        (
            plain(vec![name(), Node::Group(plain(vec![]))]),
            "A condition group is empty. Add a condition to it or remove it.",
        ),
        (
            plain(vec![Node::Group(items(Quantifier::All, vec![]))]),
            "A condition group is empty. Add a condition to it or remove it.",
        ),
        (
            plain(vec![Node::Group(items(
                Quantifier::All,
                vec![Node::Row(text_row("courier", "==", "jnt"))],
            ))]),
            "\"courier\" is a field of the order. Type it outside items.all( … ) and items.any( … ).",
        ),
        (
            plain(vec![Node::Group(items(
                Quantifier::All,
                vec![Node::Group(items(Quantifier::Any, vec![name()]))],
            ))]),
            "items.all( … ) and items.any( … ) cannot be inside each other.",
        ),
        (
            plain(vec![Node::Row(text_row("variation", "==", "a"))]),
            "There is no field \"variation\".",
        ),
        (
            plain(vec![Node::Row(text_row("name", "!=", "a"))]),
            "unknown operator \"!=\" for \"name\"",
        ),
        (
            plain(vec![Node::Row(row("name", "==", RowValue::Number(1)))]),
            "Type the text in quotes, like name == \"…\"",
        ),
    ];
    for (root, said) in cases {
        let error = tree_to_filter(&Tree { root }).unwrap_err();
        assert_eq!((error.at, error.message.as_str()), (None, said));
    }
    for typed in ["", "31-12-2026", "2026-2-3"] {
        let root = plain(vec![Node::Row(row(
            "ship_by",
            "<",
            RowValue::Time(typed.into()),
        ))]);
        assert_eq!(
            tree_to_filter(&Tree { root }).unwrap_err().to_string(),
            "Ship by needs a date typed as yyyy-mm-dd, for example 2026-12-31.",
            "{typed:?}"
        );
    }
}
