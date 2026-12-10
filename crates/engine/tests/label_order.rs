//! The label order of a group (groups.md, config.md): the keys as the files write them, the chained
//! sort with ties broken by the next key and then by reading position alone; each field sorting by
//! its own value; the read order of no key; the legacy order built from two fields, of a rule or
//! a saved batch whose file holds none, and written in by Check data; a group's own order over the
//! rule's; order fields that split a content into runs; `config.toml` read and written with it, and
//! a batch's rule snapshot keeping it.

use jiff::civil::date;
use packing_engine::accounts::OrderAccount;
use packing_engine::copies::Copy;
use packing_engine::ids::{BatchId, CourierCode, TrackingId};
use packing_engine::label_order::{Direction, LabelOrder, LabelOrderError, SortField, SortKey};
use packing_engine::record::{Area, LabelSortRule};
use packing_engine::sorting::{SortedBatch, plan_of, sort_batch};
use packing_engine::workflows::{
    BUNDLED_PARSER, GroupEdit, NewRule, RuleEdit, Workflows, add_rule, load_workflows,
    rules_without_order, write_legacy_orders, write_rule,
};
use testkit::{copy, slip_line as line};

#[test]
fn a_key_reads_as_a_field_and_asc_or_desc_and_prints_one_way() {
    let cases: [(&str, Result<&str, LabelOrderError>); 7] = [
        ("total_quantity desc", Ok("total_quantity desc")),
        ("Total_Quantity DESC", Ok("total_quantity desc")),
        ("name", Ok("name asc")),
        ("  ship_by   asc ", Ok("ship_by asc")),
        (
            "units desc",
            Err(LabelOrderError::NotAField("units".into())),
        ),
        (
            "name down",
            Err(LabelOrderError::NotADirection("down".into())),
        ),
        (
            "name asc desc",
            Err(LabelOrderError::NotADirection("desc".into())),
        ),
    ];
    for (text, want) in cases {
        let got = text.parse::<SortKey>().map(|key| key.to_string());
        assert_eq!(got, want.map(str::to_string), "{text:?}");
    }
    assert!(
        LabelOrder::parse::<&str>(&[]).unwrap().is_read(),
        "no key at all is the read order"
    );
    assert_eq!(
        LabelOrder::parse(&["name asc", "total_quantity desc", "name desc"]).unwrap_err(),
        LabelOrderError::Twice("name".into())
    );
    assert_eq!(
        LabelOrder::legacy().texts(),
        ["content_orders desc", "order_content asc"],
        "the legacy order: most orders of the same content first, then the content as text"
    );
    assert_eq!(
        LabelOrder::legacy().keys(),
        [
            SortKey::new(SortField::ContentOrders, Direction::Descending),
            SortKey::new(SortField::OrderContent, Direction::Ascending),
        ]
    );
}

#[test]
fn an_order_says_itself_in_the_windows_words_and_the_read_order_by_its_name() {
    let said = |texts: &[&str]| LabelOrder::parse(texts).unwrap().describe();
    assert_eq!(LabelOrder::read().describe(), "Read order");
    assert_eq!(
        LabelOrder::legacy().describe(),
        "Orders of the same content High to low, then by Order content A to Z",
        "the legacy order has no name of its own"
    );
    assert_eq!(
        said(&["total_quantity desc", "name asc"]),
        "Total quantity High to low, then by Product name A to Z"
    );
    assert_eq!(
        said(&["order_content asc", "content_orders desc"]),
        "Order content A to Z, then by Orders of the same content High to low"
    );
    assert_eq!(
        said(&["content_orders desc"]),
        "Orders of the same content High to low"
    );
    assert_eq!(
        said(&["ship_by asc", "line_quantity asc", "courier desc"]),
        "Ship by Earliest first, then by Line quantity Low to high, then by Courier Z to A"
    );
    assert_eq!(said(&["ship_by desc"]), "Ship by Latest first");
    let labels: Vec<&str> = SortField::ALL.iter().map(|field| field.label()).collect();
    assert_eq!(
        labels,
        [
            "Orders of the same content",
            "Order content",
            "Total quantity",
            "Different items",
            "Line quantity",
            "Product name",
            "Display name",
            "Variation",
            "Seller SKU",
            "Courier",
            "Ship by",
            "Account",
            "Shop",
            "Address",
            "Order ID",
            "Tracking ID",
        ]
    );
}

#[test]
fn a_label_order_that_cannot_be_read_says_why() {
    let cases = [
        (
            LabelOrderError::NotAField("units".into()),
            "\"units\" is not a field labels sort by (content_orders, order_content, total_quantity,",
        ),
        (
            LabelOrderError::NotADirection("down".into()),
            "\"down\": a field is followed by asc or desc only",
        ),
        (
            LabelOrderError::Twice("name".into()),
            "\"name\" is in the label order twice",
        ),
    ];
    for (error, start) in cases {
        let message = error.to_string();
        assert!(message.starts_with(start), "{message}");
    }
    assert!(
        LabelOrderError::NotAField("units".into())
            .to_string()
            .ends_with("order_id, tracking_id)")
    );
}

fn order(id: u64, lines: &[(&str, i64)]) -> Copy {
    let lines = lines
        .iter()
        .map(|&(name, quantity)| line(name, "", "", quantity))
        .collect();
    copy(&format!("58000000000000{id:04}"), 0, id as u16, lines)
}

/// A rule of one group `Z` with no filter, its label order the rule's or the group's own.
fn rule(rule_order: Option<&str>, group_order: Option<&str>) -> Workflows {
    let line =
        |order: Option<&str>| order.map_or(String::new(), |o| format!("label_order = {o}\n"));
    let config = format!(
        "schema = \"1.0\"\n[[label_sort_rules]]\nname = \"harian\"\n{}\
         [[label_sort_rules.label_groups]]\ncode = \"Z\"\nname = \"Lainnya\"\n{}",
        line(rule_order),
        line(group_order),
    );
    load_workflows(BUNDLED_PARSER, &config).unwrap()
}

fn sorted(copies: &[Copy], workflows: &Workflows) -> SortedBatch {
    let kept: Vec<usize> = (0..copies.len()).collect();
    let plan = plan_of(&workflows.sort_rules[0]);
    sort_batch(copies, &kept, &plan, BatchId::new(1), &workflows.couriers)
}

/// The printing order as the copies' places in `copies`.
fn printed(sorted: &SortedBatch) -> Vec<usize> {
    sorted
        .printing_order()
        .into_iter()
        .map(|(_, copy)| copy)
        .collect()
}

/// The owner's example: total quantity high to low, then different items high to low, then the
/// product name A to Z.
const OWNERS_ORDER: &str = r#"["total_quantity desc", "distinct_items desc", "name asc"]"#;

fn owners_orders() -> Vec<Copy> {
    vec![
        order(1, &[("Sepatu", 1)]),
        order(2, &[("Jok", 2), ("Spion", 1)]),
        order(3, &[("Knalpot", 3)]),
        order(4, &[("Ban", 1)]),
        order(5, &[("Ban", 1), ("Jok", 1), ("Spion", 1)]),
        order(6, &[("Sepatu", 1)]),
        order(7, &[("Knalpot", 3)]),
    ]
}

#[test]
fn the_keys_chain_each_one_ordering_what_the_ones_before_left_tied() {
    let copies = owners_orders();
    let sorted = sorted(&copies, &rule(Some(OWNERS_ORDER), None));
    // Three units: three items before one; then the two orders of three Knalpot in reading
    // position. One unit: Ban before Sepatu, the two Sepatu in reading position.
    assert_eq!(printed(&sorted), [4, 1, 2, 6, 3, 0, 5]);
    let runs: Vec<usize> = sorted.groups[0]
        .contents
        .iter()
        .map(|run| run.orders.len())
        .collect();
    assert_eq!(runs, [1, 1, 2, 1, 2], "the same content stays one run");
}

/// Three orders of one line each, every field's value in the order 2, 0, 1 from low to high.
fn three_orders() -> Vec<Copy> {
    let values = [
        ("Bb", "Merah", "S-2", 2, "Bali", 9),
        ("Cc", "Putih", "S-3", 3, "Jawa Barat", 10),
        ("Aa", "Hitam", "S-1", 1, "Aceh", 8),
    ];
    let rank = [2, 3, 1];
    values
        .iter()
        .zip(rank)
        .map(|(&(name, variation, sku, quantity, province, day), rank)| {
            let mut copy = order(rank, &[]);
            copy.lines = vec![line(name, variation, sku, quantity)];
            copy.tracking_id = Some(TrackingId::new(format!("JY000000000{rank}")));
            copy.ship_by_date = Some(date(2026, 10, day));
            copy.area = Area {
                province: Some(province.into()),
                city: None,
                district: None,
            };
            let shop = format!("Toko {rank}");
            copy.account = Some(OrderAccount {
                account: shop.clone(),
                shop: Some(shop),
            });
            copy
        })
        .collect()
}

#[test]
fn each_field_sorts_by_its_own_value() {
    let copies = three_orders();
    let fields = [
        SortField::TotalQuantity,
        SortField::LineQuantity,
        SortField::Name,
        SortField::DisplayName,
        SortField::Variation,
        SortField::SellerSku,
        SortField::ShipBy,
        SortField::Account,
        SortField::Shop,
        SortField::Address,
        SortField::OrderId,
        SortField::TrackingId,
    ];
    for field in fields {
        let field = field.as_str();
        let low = sorted(&copies, &rule(Some(&format!(r#"["{field} asc"]"#)), None));
        assert_eq!(printed(&low), [2, 0, 1], "{field} asc");
        let high = sorted(&copies, &rule(Some(&format!(r#"["{field} desc"]"#)), None));
        assert_eq!(printed(&high), [1, 0, 2], "{field} desc");
    }
}

#[test]
fn a_group_with_an_order_of_its_own_does_not_use_the_rules() {
    let copies = owners_orders();
    let by_name = r#"["name desc"]"#;
    let own = sorted(&copies, &rule(Some(OWNERS_ORDER), Some(by_name)));
    let rules = sorted(&copies, &rule(Some(by_name), None));
    assert_eq!(printed(&own), printed(&rules));
    // Item by item: Spion; Sepatu ×2; Knalpot ×2; Jok then Spion; Ban then Jok; Ban.
    assert_eq!(printed(&own), [0, 5, 2, 6, 1, 4, 3]);
    assert_eq!(
        printed(&sorted(&copies, &rule(None, None))),
        [2, 6, 0, 5, 3, 4, 1],
        "no order: the legacy order"
    );
}

#[test]
fn the_legacy_order_is_two_fields_and_a_tie_keeps_its_reading_position() {
    // Upper case before lower case, a quantity as a number, item by item.
    let copies = vec![
        order(1, &[("ban", 1)]),
        order(2, &[("Ban", 2)]),
        order(3, &[("Ban", 10)]),
        order(4, &[("ban", 1)]),
        order(5, &[("Ban", 2), ("Jok", 1)]),
        order(6, &[("Ban", 2)]),
    ];
    let legacy = printed(&sorted(&copies, &rule(None, None)));
    assert_eq!(legacy, [1, 5, 0, 3, 4, 2]);
    let built = r#"["content_orders desc", "order_content asc"]"#;
    assert_eq!(printed(&sorted(&copies, &rule(Some(built), None))), legacy);
    let content = r#"["order_content desc"]"#;
    assert_eq!(
        printed(&sorted(&copies, &rule(Some(content), None))),
        [0, 3, 2, 4, 1, 5]
    );
    let count = r#"["content_orders desc"]"#;
    assert_eq!(
        printed(&sorted(&copies, &rule(Some(count), None))),
        [0, 1, 3, 5, 2, 4],
        "two orders of each of two contents, in reading position, then the rest"
    );
}

#[test]
fn an_order_field_splits_a_content_and_an_order_with_no_value_goes_last() {
    let mut copies = vec![
        order(1, &[("Sepatu", 1)]),
        order(2, &[("Sepatu", 1)]),
        order(3, &[("Sepatu", 1)]),
        order(4, &[("Jok", 1)]),
    ];
    copies[0].ship_by_date = Some(date(2026, 10, 9));
    copies[1].ship_by_date = Some(date(2026, 10, 8));
    copies[2].ship_by_date = None;
    copies[3].ship_by_date = Some(date(2026, 10, 9));
    let early = sorted(&copies, &rule(Some(r#"["ship_by asc", "name asc"]"#), None));
    assert_eq!(printed(&early), [1, 3, 0, 2]);
    let runs: Vec<usize> = early.groups[0]
        .contents
        .iter()
        .map(|run| run.orders.len())
        .collect();
    assert_eq!(
        runs,
        [1, 1, 2],
        "Sepatu in two runs: the Jok of the 9th comes between"
    );
    let late = sorted(&copies, &rule(Some(r#"["ship_by desc"]"#), None));
    assert_eq!(
        printed(&late),
        [0, 3, 1, 2],
        "no date last in either direction; the two of the 9th as read"
    );

    copies[0].courier = Some(CourierCode::new("jnt-express"));
    copies[1].courier = Some(CourierCode::new("spx"));
    let workflows = rule(Some(r#"["courier asc"]"#), None);
    let names: Vec<&str> = ["jnt-express", "spx"]
        .iter()
        .map(|code| {
            workflows
                .couriers
                .iter()
                .find(|c| c.code.as_str() == *code)
                .unwrap()
                .name
                .as_str()
        })
        .collect();
    assert!(names[0] < names[1], "{names:?}");
    assert_eq!(
        printed(&sorted(&copies, &workflows)),
        [0, 1, 2, 3],
        "by name, then no courier, as read"
    );
}

const ORDERED: &str = r#"schema = "1.0"

# The rule for the usual days.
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
"#;

fn keys(order: &LabelOrder) -> Vec<String> {
    order.texts()
}

#[test]
fn the_file_holds_a_rules_order_and_a_groups_own() {
    let workflows = load_workflows(BUNDLED_PARSER, ORDERED).unwrap();
    let rule = &workflows.sort_rules[0];
    assert_eq!(keys(&rule.label_order), ["total_quantity desc", "name asc"]);
    assert_eq!(
        keys(rule.groups[0].label_order.as_ref().unwrap()),
        ["ship_by asc"]
    );
    assert_eq!(rule.groups[1].label_order, None);
    let snapshot = rule.snapshot();
    assert_eq!(snapshot.label_order, Some(rule.label_order.clone()));
    assert_eq!(
        snapshot.label_groups[0].label_order,
        rule.groups[0].label_order
    );

    let bad = ORDERED.replace("\"ship_by asc\"", "\"ship_by soon\"");
    let error = load_workflows(BUNDLED_PARSER, &bad).unwrap_err();
    assert_eq!((error.line, error.col), (12, 16), "{error}");
    assert!(
        error.message.starts_with("label_order: \"soon\""),
        "{error}"
    );
    let twice = ORDERED.replace("\"ship_by asc\"", "\"name\", \"name desc\"");
    let error = load_workflows(BUNDLED_PARSER, &twice).unwrap_err();
    assert_eq!((error.line, error.col), (12, 15), "{error}");
}

fn edits(workflows: &Workflows) -> Vec<GroupEdit> {
    workflows.sort_rules[0]
        .groups
        .iter()
        .enumerate()
        .map(|(at, group)| GroupEdit {
            code: group.code.clone(),
            name: group.name.clone(),
            filter: group.filter.as_ref().map(|filter| filter.text.clone()),
            label_order: group.label_order.clone(),
            origin: Some(at),
        })
        .collect()
}

#[test]
fn an_order_is_written_only_when_it_changes_and_the_read_order_as_an_empty_list() {
    let workflows = load_workflows(BUNDLED_PARSER, ORDERED).unwrap();
    let same = RuleEdit {
        label_order: workflows.sort_rules[0].label_order.clone(),
        groups: edits(&workflows),
    };
    let (written, _) = write_rule(BUNDLED_PARSER, ORDERED, "harian", &same).unwrap();
    assert_eq!(
        written, ORDERED,
        "the same order keeps its spelling and its comment"
    );

    let mut changed = same.clone();
    changed.label_order = LabelOrder::read();
    changed.groups[0].label_order = None;
    changed.groups[1].label_order = Some(
        LabelOrder::new(vec![SortKey::new(
            SortField::Courier,
            Direction::Descending,
        )])
        .unwrap(),
    );
    let (written, again) = write_rule(BUNDLED_PARSER, ORDERED, "harian", &changed).unwrap();
    assert!(!written.contains("total_quantity"), "{written}");
    assert!(
        written.contains("name = \"harian\"\nlabel_order = []"),
        "{written}"
    );
    assert!(!written.contains("ship_by"), "{written}");
    assert!(
        written.contains("name = \"Lainnya\"\nlabel_order = [\"courier desc\"]"),
        "{written}"
    );
    assert!(
        written.contains("# The rule for the usual days."),
        "{written}"
    );
    let rule = &again.sort_rules[0];
    assert!(rule.label_order.is_read());
    assert_eq!(
        keys(rule.groups[1].label_order.as_ref().unwrap()),
        ["courier desc"]
    );
}

#[test]
fn a_rule_with_none_prints_in_the_legacy_order_until_check_data_writes_it_in() {
    let before = ORDERED.replace("label_order = [\"total_quantity desc\", \"name\"]", "");
    let rule = &load_workflows(BUNDLED_PARSER, &before).unwrap().sort_rules[0];
    assert_eq!(rule.label_order, LabelOrder::legacy());
    assert_eq!(rules_without_order(&before), ["harian"]);
    assert!(rules_without_order(ORDERED).is_empty());

    let (written, workflows) = write_legacy_orders(BUNDLED_PARSER, &before).unwrap();
    assert!(
        written.contains(
            "name = \"harian\"\nlabel_order = [\"content_orders desc\", \"order_content asc\"]"
        ),
        "{written}"
    );
    assert!(
        written.contains("label_order = [\"ship_by asc\"]"),
        "a group's own order stays: {written}"
    );
    assert_eq!(workflows.sort_rules[0].label_order, LabelOrder::legacy());
    assert!(rules_without_order(&written).is_empty());

    let (written, workflows) = add_rule(BUNDLED_PARSER, ORDERED, "baru", NewRule::Empty).unwrap();
    assert!(
        workflows.sort_rules[1].label_order.is_read(),
        "a new rule prints as read"
    );
    assert!(rules_without_order(&written).is_empty());
}

#[test]
fn a_batch_keeps_the_orders_in_its_rule_snapshot_as_text() {
    let workflows = load_workflows(BUNDLED_PARSER, ORDERED).unwrap();
    let snapshot = workflows.sort_rules[0].snapshot();
    let written = toml::to_string(&snapshot).unwrap();
    assert!(
        written.contains(r#"label_order = ["total_quantity desc", "name asc"]"#),
        "{written}"
    );
    assert!(
        written.contains(r#"label_order = ["ship_by asc"]"#),
        "{written}"
    );
    let read: LabelSortRule = toml::from_str(&written).unwrap();
    assert_eq!(read, snapshot);

    let read = LabelSortRule {
        label_order: Some(LabelOrder::read()),
        ..snapshot.clone()
    };
    let written = toml::to_string(&read).unwrap();
    assert!(written.contains("label_order = []"), "{written}");
    assert_eq!(toml::from_str::<LabelSortRule>(&written).unwrap(), read);

    let before = LabelSortRule {
        label_order: None,
        ..snapshot
    };
    let written = toml::to_string(&before).unwrap();
    let head = written.split("[[label_groups]]").next().unwrap();
    assert!(!head.contains("label_order"), "{written}");
    let again = toml::from_str::<LabelSortRule>(&written).unwrap();
    assert_eq!(again, before, "a batch saved with none keeps none");
    assert_eq!(
        again.order(),
        LabelOrder::legacy(),
        "and prints in the legacy order"
    );

    let bad = written.replacen("name = ", "label_order = [\"name sideways\"]\nname = ", 1);
    let error = toml::from_str::<LabelSortRule>(&bad).unwrap_err();
    assert!(error.to_string().contains("\"sideways\""), "{error}");
}
