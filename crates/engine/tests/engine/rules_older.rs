//! Syntax 1 of the sort rules in the words of today: the same labels pass, and what syntax 1 refused
//! is refused in its words.

use packing_engine::rules::{convert_filter, convert_sort_key, format_condition, parse_filter};

#[test]
fn a_filter_of_syntax_1_is_written_in_the_words_of_today() {
    let cases = [
        ("courier equals \"jnt\"", "courier == \"jnt\""),
        ("courier is_empty", "courier == \"\""),
        ("courier contains \"J&T\"", "courier.contains(\"J&T\")"),
        (
            "tracking_id starts_with \"JY\"",
            "tracking_id.starts_with(\"JY\")",
        ),
        ("not tracking_id is_empty", "tracking_id != \"\""),
        ("not (shop EQUALS \"Toko\")", "shop != \"Toko\""),
        ("not not shop equals \"a\"", "not shop != \"a\""),
        ("not shop contains \"a\"", "not shop.contains(\"a\")"),
        // The name of no courier held no text, not even the empty one.
        ("courier contains \"\"", "courier != \"\""),
        ("shop contains \"\"", "shop.contains(\"\")"),
        ("total_quantity = 1", "total_quantity == 1"),
        ("not distinct_items != 1", "not distinct_items != 1"),
        ("ship_by <= \"2026-10-08\"", "ship_by <= \"2026-10-08\""),
        ("ship_by = \"2026-10-08\"", "ship_by == \"2026-10-08\""),
        // A label with no date passed no comparison.
        (
            "ship_by != \"2026-10-08\" and shop is_empty",
            "(ship_by < \"2026-10-08\" or ship_by > \"2026-10-08\") and shop == \"\"",
        ),
        (
            "name contains \"a \\\"b\\\"\"",
            "items.any(name.contains(\"a \\\"b\\\"\"))",
        ),
        (
            "not name contains \"a\"",
            "not items.any(name.contains(\"a\"))",
        ),
        ("not variation is_empty", "not items.any(variant == \"\")"),
        ("seller_sku equals \"A-1\"", "items.any(sku == \"A-1\")"),
        ("line_quantity != 2", "items.any(quantity != 2)"),
        (
            "display_name starts_with \"a\"",
            "items.any(display_name.starts_with(\"a\"))",
        ),
        // Neighbours of one `or` share an item; parts of an `and` never do.
        (
            "name contains \"a\" or (variation is_empty or line_quantity = 2)",
            "items.any(name.contains(\"a\") or variant == \"\" or quantity == 2)",
        ),
        (
            "name contains \"a\" or not name contains \"b\" or name contains \"c\"",
            "items.any(name.contains(\"a\")) or not items.any(name.contains(\"b\")) or \
             items.any(name.contains(\"c\"))",
        ),
        (
            "name contains \"a\" or courier is_empty or name contains \"b\" or name contains \"c\"",
            "items.any(name.contains(\"a\")) or courier == \"\" or \
             items.any(name.contains(\"b\") or name.contains(\"c\"))",
        ),
        (
            "distinct_items = 1 and name contains \"sepatu\"\nand (variation is_empty or variation contains \"hitam\")\n",
            "distinct_items == 1 and items.any(name.contains(\"sepatu\")) and \
             items.any(variant == \"\" or variant.contains(\"hitam\"))",
        ),
    ];
    for (old, new) in cases {
        assert_eq!(convert_filter(old).unwrap(), new, "{old}");
        assert_eq!(format_condition(&parse_filter(new).unwrap()), new);
    }
}

#[test]
fn what_syntax_1_refused_is_refused_in_its_words() {
    let cases = [
        ("", "line 1, column 1: Type a condition."),
        (
            "name == \"a\"",
            "line 1, column 6: After name, type one of these: contains, equals, starts_with, is_empty.",
        ),
        (
            "name contains \"a\"\nand total_quantity == 1",
            "line 2, column 20: After total_quantity, type one of these: =, !=, <, <=, >, >=.",
        ),
        (
            "variation contains a",
            "line 1, column 20: Type the text in quotes after variation contains.",
        ),
        (
            "total_quantity = a",
            "line 1, column 18: Type a whole number after total_quantity =.",
        ),
        (
            "ship_by = \"tomorrow\"",
            "line 1, column 11: Type a date in quotes after ship_by =, for example \"2026-12-31\".",
        ),
        (
            "variant is_empty",
            "line 1, column 1: There is no field \"variant\".",
        ),
        (
            "items.any(name contains \"a\")",
            "line 1, column 1: There is no field \"items\".",
        ),
    ];
    for (text, error) in cases {
        assert_eq!(convert_filter(text).unwrap_err().to_string(), error);
    }
}

#[test]
fn a_key_of_a_label_order_takes_the_name_of_today() {
    for (old, new) in [
        ("variation asc", "variant asc"),
        (" Seller_SKU  desc", " sku  desc"),
        ("line_quantity", "quantity"),
        ("name asc", "name asc"),
        ("Total_quantity desc", "Total_quantity desc"),
        ("", ""),
    ] {
        assert_eq!(convert_sort_key(old), new);
    }
}
