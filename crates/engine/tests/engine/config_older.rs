//! A `config.toml` of format 1.x and of 2.x converted to 3.0: the filters and the label orders in the
//! words of today and the line that says so; of 1.x the sort rules' keys renamed and a rule without an
//! order given the legacy one; the accounts, the comments and the order of lines kept.

use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, convert_config, load_workflows, migrate_config, older_config,
    older_delete_days, unknown_rules_keys,
};

/// A made-up 1.0 file: an account, a rule with an order of its own and a group with another, and a
/// rule without one.
const OLDER: &str = r#"schema = "1.0"

[[accounts]]
name = "Toko Alfa"
shops = ["Toko Alfa", "Toko Alfa Official"]

# The label_order of a rule is the order its labels print in.
[[label_sort_rules]]
name = "harian"
label_order = ["total_quantity desc", "name"] # biggest first

[[label_sort_rules.label_groups]]
code = "A"
name = "Sepatu"
filter = 'name contains "sepatu"'
label_order = ["ship_by asc"]

[[label_sort_rules.label_groups]]
code = "Z"
name = "Lainnya"

[[label_sort_rules]]
name = "tanpa urutan"

[[label_sort_rules.label_groups]]
code = "Z"
name = "Lainnya"
"#;

/// A made-up 2.0 file: a comment after its schema, a filter over two lines, and the three item
/// fields that have another name now.
const FORMAT_2: &str = r#"# Mine.
schema = "2.0" # the format

item_name_separators = [" | "]

# The rule for the usual days.
[[sort_rules]]
name = "harian"
order_by = ["variation asc", "Seller_SKU desc", "name asc"] # colours together

# Shoes first.
[[sort_rules.groups]]
code = "A"
name = "Sepatu"
filter = '''
distinct_items = 1 and name contains "sepatu"
and (variation is_empty or variation contains "hitam")
''' # black, or no colour
order_by = [
    "line_quantity desc", # big ones
]

[[sort_rules.groups]]
code = "B"
name = "Kurir"
filter = "not courier equals \"gojek\""

[[sort_rules.groups]]
code = "Z"
name = "Lainnya"
"#;

#[test]
fn a_2_0_file_changes_its_filters_and_orders_and_says_how_they_are_written() {
    let converted = convert_config(FORMAT_2).unwrap();
    let expected = FORMAT_2
        .replace(
            "schema = \"2.0\" # the format\n",
            "schema = \"3.0\" # the format\nsort_rule_syntax = 2\n",
        )
        .replace(
            "\"variation asc\", \"Seller_SKU desc\"",
            "\"variant asc\", \"sku desc\"",
        )
        .replace("\"line_quantity desc\"", "\"quantity desc\"")
        .replace(
            "'''\ndistinct_items = 1 and name contains \"sepatu\"\n\
             and (variation is_empty or variation contains \"hitam\")\n'''",
            "'distinct_items == 1 and items.any(name.contains(\"sepatu\")) and \
             items.any(variant == \"\" or variant.contains(\"hitam\"))'",
        )
        .replace(
            "\"not courier equals \\\"gojek\\\"\"",
            "'courier != \"gojek\"'",
        );
    assert_eq!(converted, expected);
    let migrated = migrate_config(FORMAT_2, BUNDLED_PARSER).unwrap();
    assert_eq!(migrated.text, converted);
    assert_eq!(migrated.delete_output_pdfs_after_days, None);
    let windows = convert_config(&FORMAT_2.replace('\n', "\r\n")).unwrap();
    assert_eq!(windows.replace("\r\n", "\n"), converted);
}

#[test]
fn a_filter_the_older_format_refused_is_named_at_its_place() {
    let bad = FORMAT_2.replace("and (variation is_empty", "and (variation is");
    assert_eq!(
        convert_config(&bad).unwrap_err().to_string(),
        "config.toml, line 17, column 16: Group A: After variation, type one of these: contains, \
         equals, starts_with, is_empty."
    );
    let bad = OLDER.replace("name contains", "name has");
    assert_eq!(
        convert_config(&bad).unwrap_err().to_string(),
        "config.toml, line 15, column 16: Group A: After name, type one of these: contains, \
         equals, starts_with, is_empty."
    );
}

#[test]
fn a_1_0_file_is_written_with_the_names_of_today_and_everything_else_as_it_was() {
    let converted = convert_config(OLDER).unwrap();
    let expected = OLDER
        .replace("schema = \"1.0\"", "schema = \"3.0\"\nsort_rule_syntax = 2")
        .replace(
            "name contains \"sepatu\"",
            "items.any(name.contains(\"sepatu\"))",
        )
        .replace("label_sort_rules", "sort_rules")
        .replace("label_groups", "groups")
        .replace("label_order", "order_by")
        .replace(
            "name = \"tanpa urutan\"\n",
            "name = \"tanpa urutan\"\norder_by = [\"content_orders desc\", \"order_content asc\"]\n",
        );
    assert_eq!(converted, expected);
    assert!(
        converted.contains("# The order_by of a rule"),
        "{converted}"
    );
}

#[test]
fn the_converted_file_loads_with_its_accounts_and_orders() {
    let converted = convert_config(OLDER).unwrap();
    let workflows = load_workflows(BUNDLED_PARSER, &converted).unwrap();
    assert_eq!(workflows.accounts[0].name, "Toko Alfa");
    assert_eq!(
        workflows.accounts[0].shops,
        ["Toko Alfa", "Toko Alfa Official"]
    );
    let [harian, plain] = &workflows.sort_rules[..] else {
        panic!("two rules");
    };
    assert_eq!(
        harian.label_order.texts(),
        ["total_quantity desc", "name asc"]
    );
    assert_eq!(
        harian.groups[0].label_order.as_ref().unwrap().texts(),
        ["ship_by asc"]
    );
    assert_eq!(
        plain.label_order.texts(),
        ["content_orders desc", "order_content asc"]
    );
}

#[test]
fn only_a_1_x_or_2_x_file_is_older() {
    assert_eq!(older_config(OLDER).as_deref(), Some("1.0"));
    assert_eq!(older_config(FORMAT_2).as_deref(), Some("2.0"));
    assert_eq!(older_config(&convert_config(OLDER).unwrap()), None);
    assert_eq!(older_config("schema = \"4.0\"\n"), None);
    assert_eq!(older_config("not a file ="), None);
}

#[test]
fn a_3_0_file_is_not_converted() {
    let current = convert_config(OLDER).unwrap();
    let error = convert_config(&current).unwrap_err();
    assert!(error.to_string().contains("config.toml"), "{error}");
}

#[test]
fn a_migrated_file_that_names_a_courier_the_parser_lacks_is_an_error_naming_config_toml() {
    let migrated = migrate_config(OLDER, BUNDLED_PARSER).unwrap();
    assert_eq!(migrated.text, convert_config(OLDER).unwrap());
    assert_eq!(migrated.delete_output_pdfs_after_days, None);

    let bad = OLDER.replace(
        "name contains \"sepatu\"",
        "courier equals \"nosuchcourier\"",
    );
    let error = migrate_config(&bad, BUNDLED_PARSER).unwrap_err();
    assert!(error.to_string().contains("config.toml"), "{error}");
}

#[test]
fn the_days_of_old_output_pdfs_leave_the_file_for_app_toml() {
    let on = OLDER.replace(
        "schema = \"1.0\"\n",
        "schema = \"1.0\"\ndelete_output_pdfs_after_days = 31\n",
    );
    assert_eq!(older_delete_days(&on).unwrap(), Some(31));
    let migrated = migrate_config(&on, BUNDLED_PARSER).unwrap();
    assert_eq!(migrated.delete_output_pdfs_after_days, Some(31));
    assert_eq!(migrated.text, convert_config(OLDER).unwrap());
    assert_eq!(older_delete_days(&migrated.text).unwrap(), None);

    let zero = on.replace("= 31", "= 0");
    let error = migrate_config(&zero, BUNDLED_PARSER).unwrap_err();
    assert_eq!(
        error.to_string(),
        "config.toml, line 2, column 33: delete_output_pdfs_after_days must be at least 1"
    );
}

#[test]
fn a_3_0_file_that_still_holds_the_days_loads_and_names_the_key_as_unknown() {
    let config = format!("{BUNDLED_CONFIG}\ndelete_output_pdfs_after_days = 31\n");
    load_workflows(BUNDLED_PARSER, &config).unwrap();
    assert_eq!(older_delete_days(&config).unwrap(), None);
    let unknown = unknown_rules_keys(BUNDLED_PARSER, &config);
    assert_eq!(unknown.len(), 1);
    assert_eq!(
        (unknown[0].0, unknown[0].1.path.as_str()),
        ("config.toml", "delete_output_pdfs_after_days")
    );
}
