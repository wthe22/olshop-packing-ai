//! A `config.toml` of format 1.x converted to 2.0: the sort rules' keys renamed, a rule without an
//! order given the legacy one, and the accounts, the comments and the order of lines kept.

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

#[test]
fn a_1_0_file_is_written_with_the_2_0_names_and_everything_else_as_it_was() {
    let converted = convert_config(OLDER).unwrap();
    let expected = OLDER
        .replace("schema = \"1.0\"", "schema = \"2.0\"")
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
fn only_a_1_x_file_is_older() {
    assert_eq!(older_config(OLDER).as_deref(), Some("1.0"));
    assert_eq!(older_config(&convert_config(OLDER).unwrap()), None);
    assert_eq!(older_config("schema = \"3.0\"\n"), None);
    assert_eq!(older_config("not a file ="), None);
}

#[test]
fn a_2_0_file_is_not_converted() {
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
fn a_2_0_file_that_still_holds_the_days_loads_and_names_the_key_as_unknown() {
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
