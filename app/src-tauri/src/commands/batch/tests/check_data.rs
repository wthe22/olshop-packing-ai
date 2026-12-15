//! Check data: a date checked whose shops no account lists, and a logo or tag named from the page.

use super::*;

#[test]
fn a_date_whose_shops_no_account_lists_is_still_checked_and_its_label_order_fixed() {
    let Some((program, state, _guard)) = started("app-check-no-account") else {
        return skipped();
    };
    read(&state);
    save(&state);
    let folder = DateFolder::new(&program.path().join("data"), date());
    let mut files = DateFiles::read(&folder, false).unwrap();
    let mut before = files.day().clone();
    for live in before.live.values_mut() {
        live.saved.sort_rule.label_order = None;
    }
    files
        .change(packing_store::OperationKind::Fix, before)
        .unwrap();
    // Its shops in no account now: each order keeps its shop.
    settings::change_accounts(program.path(), |accounts| {
        *accounts = vec![account("Toko Baru", &["Toko Baru"])];
        Ok(())
    })
    .unwrap();
    let (steps, _) = std::sync::mpsc::channel();
    let checked = |state: &AppState| {
        serde_json::to_value(check_with_labels(state, DAY, steps.clone()).unwrap()).unwrap()
    };
    let found = checked(&state);
    assert_eq!(found["kind"], "read");
    assert_eq!(found["differences"], json!([]), "the shops kept");
    assert_eq!(found["no_label_order"], json!([1]));
    fix_label_orders(&state, DAY).unwrap();
    assert_eq!(checked(&state)["no_label_order"], json!([]));
}

#[test]
fn check_data_names_a_tag_and_lists_an_unknown_logo_with_its_pictures() {
    use packing_batch::{Unseen, UnseenWhat};
    use packing_engine::ids::BatchId;

    use crate::commands::batch::logo::remember_tag_answer;
    use crate::commands::day::read_again::UnknownView;

    let Some((program, state, _guard)) = started("app-check-name") else {
        return skipped();
    };
    let jnt = LogoAnswer::Courier {
        name: "J&T Express".into(),
    };
    assert!(
        !remember_tag_answer(&state, "ZZQ", &LogoAnswer::Skip)
            .unwrap()
            .1
    );
    assert!(remember_tag_answer(&state, "ZZQ", &LogoAnswer::NotCourier).is_err());
    assert!(remember_tag_answer(&state, "ZZQ", &jnt).unwrap().1);
    let rules = fs::read_to_string(program.path().join("data").join(PARSER_FILE)).unwrap();
    assert!(rules.contains("ZZQ"), "{rules}");

    let ids = vec![OrderId::new("580000000000000101")];
    let mark = |what: UnseenWhat, page| Unseen {
        tracking_id: matches!(what, UnseenWhat::Logo(_)).then(|| "TG0000001234".to_string()),
        batch: BatchId::FIRST,
        what,
        pages: 1,
        order_ids: ids.clone(),
        page,
    };
    // The test labels carry no header image: the logo has no picture, its page has.
    let hash = "0123456789abcdef".to_string();
    let page = Some((inputs()[0].clone(), 0));
    let views = state
        .with_worker(|worker| {
            UnknownView::of(
                vec![
                    mark(UnseenWhat::Logo(hash.clone()), page.clone()),
                    mark(UnseenWhat::Logo(hash), None),
                    mark(UnseenWhat::Tag("GRB".into()), page.clone()),
                ],
                worker,
            )
        })
        .unwrap();
    let views = serde_json::to_value(views).unwrap();
    assert_eq!(
        views.as_array().unwrap().len(),
        2,
        "a logo once over its batches"
    );
    assert_eq!(views[0]["orders"], 2);
    assert_eq!(views[0]["tracking_id"], "TG0000001234");
    assert_eq!(views[1]["tracking_id"], Value::Null);
    assert_eq!(views[0]["picture"], Value::Null);
    assert!(
        views[0]["page"]
            .as_str()
            .unwrap()
            .starts_with("data:image/png")
    );
    assert_eq!(views[1]["kind"], "tag");
    assert_eq!(views[1]["picture"], Value::Null);
    assert!(views[1]["page"].as_str().is_some());
}
