//! Check data: a date checked whose shops no account lists, and an unknown logo listed from the page.

use super::*;

#[test]
fn a_date_whose_shops_no_account_lists_is_still_checked() {
    let (program, state, _guard) = started("app-check-no-account");
    read(&state);
    save(&state);
    // Its shops in no account now: each order keeps its shop.
    settings::change_accounts(program.path(), |accounts| {
        *accounts = vec![account("Toko Baru", &["Toko Baru"])];
        Ok(())
    })
    .unwrap();
    let (steps, _) = std::sync::mpsc::channel();
    let found = serde_json::to_value(check_with_labels(&state, DAY, steps).unwrap()).unwrap();
    assert_eq!(found["kind"], "read");
    assert_eq!(found["differences"], json!([]), "the shops kept");
}

#[test]
fn a_damaged_stored_input_is_named_and_no_download_is_asked() {
    let (_program, state, _guard) = started("app-check-damaged");
    read(&state);
    save(&state);
    let dir = state.with_data(|data| Ok(data.dir.clone())).unwrap();
    let input = (fs::read_dir(packing_store::DateFolder::new(&dir, date()).dir()).unwrap())
        .map(|entry| entry.unwrap().path())
        .find(|path| packing_store::is_input_name(&path.file_name().unwrap().to_string_lossy()))
        .unwrap();
    fs::write(&input, b"not a PDF").unwrap();
    let (steps, _) = std::sync::mpsc::channel();
    let found = serde_json::to_value(check_with_labels(&state, DAY, steps).unwrap()).unwrap();
    assert_eq!(found["kind"], "not_read");
    assert_eq!(
        found["why"],
        format!(
            "{} is damaged and cannot be read as a PDF.",
            input.display()
        )
    );
}

#[test]
fn search_finds_the_orders_whose_shop_no_account_lists() {
    let (program, state, _guard) = started("app-search-no-account");
    read(&state);
    save(&state);
    let orders = |filter: &str| search::find(&state, filter, None).unwrap()["orders"].clone();
    let none = "account equals \"No account\"";
    let before = orders(none);
    settings::change_accounts(program.path(), |accounts| {
        *accounts = vec![account("Toko Baru", &["Toko Baru"])];
        Ok(())
    })
    .unwrap();
    assert_eq!((before, orders(none)), (0.into(), 4.into()));
}

#[test]
fn check_data_lists_an_unknown_logo_with_its_pictures() {
    use packing_batch::Unseen;
    use packing_engine::ids::BatchId;

    use crate::commands::day::check::UnknownView;

    let (_program, state, _guard) = started("app-check-name");
    let ids = vec![OrderId::new("580000000000000101")];
    let mark = |hash: &str, page| Unseen {
        tracking_id: (hash == "0123456789abcdef").then(|| "TG0000001234".to_string()),
        batch: BatchId::FIRST,
        hash: hash.to_string(),
        pages: 1,
        order_ids: ids.clone(),
        page,
    };
    // The test labels carry no header image: the logo has no picture, its page has.
    let hash = "0123456789abcdef";
    let page = Some((inputs()[0].clone(), 0));
    let views = state
        .with_worker(|worker| {
            UnknownView::of(
                vec![
                    mark(hash, page.clone()),
                    mark(hash, None),
                    mark("fedcba9876543210", page.clone()),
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
    assert_eq!(views[1]["picture"], Value::Null);
    assert!(views[1]["page"].as_str().is_some());
}
