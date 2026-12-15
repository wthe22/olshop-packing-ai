//! Search on the saved repeat fixture: every field of a row, ranges, pages and a stopped search,
//! Export, Select all and a reprint of the ticked orders, its marks, and a lost output restored.

use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use serde_json::{Value, json};

use super::{DAY, GROUP_FILE, day, read, save, skipped, started};
use crate::AppState;
use crate::commands::day::{overview, restore_file};
use crate::commands::search::{
    Asked, DateRange, News, ReprintChoice, STOPPED, Selection, export_csv, more, reprint_orders,
    reprinted_orders, search, selected, selection, shown_query,
};

/// A filter every order matches.
pub(super) const ALL: &str = "name contains \"\"";

/// What a row's details show of the order of `Jok Kulit Vario | Custom` in the saved fixtures.
fn assert_details(row: &Value) {
    let wanted = json!({
        "items": [{"name": "Jok Kulit Vario | Custom", "variant": "", "quantity": 1, "sku": "SELL-JOK-01"}],
        "area": {"province": "DKI JAKARTA", "city": "KOTA CONTOH BARAT", "district": "KEBON CONTOH"},
        "ship_by": DAY, "total_quantity": 1, "pickup_code": null, "weight": {"grams": 1000},
    });
    for (key, value) in wanted.as_object().unwrap() {
        assert_eq!(&row[key], value, "{key}");
    }
}

/// A whole search, oldest first, page after page until no more come: its rows, and its orders,
/// those a tick can take and its batches at its end.
pub(super) fn find(
    state: &AppState,
    filter: &str,
    range: Option<&DateRange>,
) -> Result<Value, String> {
    let stop = AtomicBool::new(false);
    let mut rows = Vec::new();
    let mut take = |news: News| rows.extend(news.rows.iter().map(|row| json!(row)));
    let asked = Asked {
        filter,
        range,
        newest_first: false,
    };
    let mut view = search(state, &asked, &stop, &mut take)?;
    while view.more {
        view = more(state, &stop, &mut take)?;
    }
    assert!(view.finished);
    Ok(
        json!({ "orders": view.found, "tickable": view.tickable, "batches": view.batches, "rows": rows }),
    )
}

/// Export writes every order found, one line per item line, the order's columns on its first; a
/// stopped export leaves no file.
fn assert_exported(state: &AppState, csv: &Path) {
    let query = shown_query(state).unwrap();
    export_csv(&query, csv, &AtomicBool::new(false), |_| {}).unwrap();
    let text = fs::read_to_string(csv).unwrap();
    let heads = "\u{feff}Read Time,Batch,Input Hash,Input Page,Shop,Order ID,Courier,Tracking ID,Qty,\
                 Product Name,Variant,SKU,Weight (g),Ship By,Province,City,District";
    assert_eq!(text.lines().next(), Some(heads));
    assert!(text.ends_with("\r\n"));
    let firsts = text.lines().filter(|line| line.starts_with(DAY)).count();
    assert_eq!(
        firsts, 4,
        "each order's first line starts with its read time"
    );
    let stopped = export_csv(&query, csv, &AtomicBool::new(true), |_| {});
    assert_eq!(stopped.err().as_deref(), Some(STOPPED));
    assert!(!csv.exists());
}

/// A search hands out a page, keeps the next one ready, and hands it out when asked; a stopped
/// one ends with an error.
fn assert_paged_and_stopped(state: &AppState) {
    let stop = AtomicBool::new(false);
    let mut told = Vec::new();
    let all = Asked {
        filter: ALL,
        range: None,
        newest_first: false,
    };
    let first = search(state, &all, &stop, |news| {
        told.push((news.done, news.all, news.rows.len()))
    })
    .unwrap();
    assert_eq!(told, [(1, 1, 2)], "a page of two, two more kept ready");
    assert_eq!((first.found, first.finished, first.more), (4, true, true));
    let mut told = Vec::new();
    let second = more(state, &stop, |news| told.push(news.rows.len())).unwrap();
    assert_eq!((told, second.more), (vec![2], false));
    let stopped = search(state, &all, &AtomicBool::new(true), |_| {});
    assert_eq!(stopped.err().as_deref(), Some(STOPPED));
}

#[test]
fn a_saved_order_is_found_reprinted_and_a_lost_output_restored() {
    let Some((program, state, _guard)) = started("app-search") else {
        return skipped();
    };
    read(&state);
    save(&state);
    state.summaries().reset(program.path().join("data"));
    let found = find(&state, ALL, None).unwrap();
    assert_eq!(
        (found["orders"].clone(), found["batches"].clone()),
        (4.into(), 1.into())
    );
    let row = &found["rows"][0];
    assert_eq!([&row["group"], &row["group_name"]], ["1-Z", "Lainnya"]);
    assert_eq!(row["file"], GROUP_FILE);
    assert_eq!(row["input"], "labels-repeat-1.pdf");
    assert!(row["input_first_page"].as_u64().unwrap() >= 1);
    let time = row["batch_time"].as_str().unwrap();
    assert!(time.len() == 5 && time.as_bytes()[2] == b':', "{time}");
    let jok = found["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["items"][0]["name"] == "Jok Kulit Vario | Custom");
    assert_details(jok.expect("the order of the Jok"));
    assert_ranges(&state);
    assert_paged_and_stopped(&state);

    find(&state, ALL, None).unwrap();
    assert_exported(&state, &program.path().join("Search.csv"));
    assert_reprinted(&state, found["rows"].as_array().unwrap());
    assert_restored(&state, &program.path().join("data").join(DAY));

    // A later date whose day.toml cannot be opened, as a folder of that name: the search of the
    // saved date alone cannot tell its orders' reprints, so it says so.
    std::fs::create_dir_all(program.path().join("data/2026-10-20/day.toml")).unwrap();
    let day = DateRange {
        from: DAY.into(),
        to: DAY.into(),
    };
    let refused = find(&state, ALL, Some(&day)).unwrap_err();
    assert!(refused.contains("2026-10-20"), "{refused}");
}

/// A range finds the orders of its dates, both ends included; a range that runs backwards and a
/// filter that does not parse are refused.
fn assert_ranges(state: &AppState) {
    let range = |from: &str, to: &str| DateRange {
        from: from.into(),
        to: to.into(),
    };
    let orders_in =
        |from: &str, to: &str| find(state, ALL, Some(&range(from, to))).unwrap()["orders"].clone();
    assert_eq!(orders_in(DAY, DAY), 4);
    assert_eq!(
        orders_in("2026-10-01", DAY),
        4,
        "a range that ends on the date"
    );
    assert_eq!(orders_in("2026-10-09", "2026-10-15"), 0, "a range after it");
    assert!(
        find(state, ALL, Some(&range("2026-10-09", DAY))).is_err(),
        "dates that run backwards"
    );
    assert!(find(state, "name has \"x\"", None).is_err());
}

/// Select all but two picks the same orders as ticking those two; their reprint is written into
/// today, listed there, and marks them in a new search and in Select all's count.
fn assert_reprinted(state: &AppState, rows: &[Value]) {
    let choice = |row: &Value| ReprintChoice {
        day: DAY.into(),
        order_id: row["order_id"].as_str().unwrap().into(),
    };
    let stop = AtomicBool::new(false);
    let all = selection(state, &[], &stop, |_| {}).unwrap();
    assert_eq!(json!(all), json!({ "orders": 4, "reprinted_before": 0 }));
    let except: Vec<ReprintChoice> = rows[2..].iter().map(choice).collect();
    let chosen = selected(state, &Selection::All { except }, &stop, |_| {}).unwrap();
    let ticked: Vec<ReprintChoice> = rows[..2].iter().map(choice).collect();
    let listed = Selection::Orders { orders: ticked };
    assert_eq!(chosen, selected(state, &listed, &stop, |_| {}).unwrap());
    let made = serde_json::to_value(reprint_orders(state, &chosen).unwrap()).unwrap();
    assert_eq!(made["errors"], Value::Array(Vec::new()));
    assert_eq!(made["made"]["file"], "Reprint 1 x2.pdf");
    let today = crate::today().to_string();
    assert_eq!(
        made["made"]["day"],
        today.as_str(),
        "written into today, which Open shows"
    );
    let shown = serde_json::to_value(overview(state, &today).unwrap()).unwrap();
    assert_eq!(shown["reprints"][0]["orders"], 2);
    assert_eq!(shown["reprints"][0]["file"], "Reprint 1 x2.pdf");
    assert!(Path::new(shown["reprints"][0]["path"].as_str().unwrap()).is_file());
    let again = find(state, ALL, None).unwrap();
    let before = selection(state, &[], &stop, |_| {}).unwrap();
    assert_eq!(json!(before)["reprinted_before"], 2);
    assert_eq!(
        again["rows"][0]["reprints"][0]["number"], 1,
        "the order printed again is marked"
    );
    assert_eq!(again["rows"][3]["reprints"], Value::Array(Vec::new()));
    let listed = serde_json::to_value(reprinted_orders(state, &today, 1).unwrap()).unwrap();
    assert_eq!(listed["orders"][0]["order_id"], rows[0]["order_id"]);
    assert_eq!(listed["orders"][1]["found"]["group"], "1-Z");
    assert!(reprinted_orders(state, &today, 2).is_err(), "no reprint 2");

    let file = "Reprint 1 x2.pdf";
    let path = Path::new(shown["reprints"][0]["path"].as_str().unwrap()).to_path_buf();
    fs::remove_file(&path).unwrap();
    let restored = serde_json::to_value(restore_file(state, &today, file).unwrap()).unwrap();
    assert_eq!(restored["restored"], true, "{restored}");
    assert!(path.is_file(), "written again from the input PDFs");
    let shown = serde_json::to_value(overview(state, &today).unwrap()).unwrap();
    assert_eq!(shown["reprints"][0]["orders"], 2, "the record unchanged");
}

/// A group PDF deleted from the date folder, its input there, is shown gone and written again.
fn assert_restored(state: &AppState, output: &Path) {
    fs::remove_file(output.join(GROUP_FILE)).unwrap();
    let missing = day(state);
    assert_eq!(
        missing["batches"][0]["pdfs"][0]["problem"], "gone",
        "the reprint opened today, so the date is checked again when it opens"
    );
    let found = find(state, ALL, None).unwrap();
    let row = &found["rows"][0];
    assert_eq!(row["file"], GROUP_FILE);
    assert_eq!(row["opens_input"], true, "its group PDF is gone");
    let input = output.join(row["stored_input"].as_str().unwrap());
    assert!(
        input.is_file(),
        "Open shows its input PDF: {}",
        input.display()
    );
    let restored = serde_json::to_value(restore_file(state, DAY, GROUP_FILE).unwrap()).unwrap();
    assert_eq!(restored["restored"], true, "{restored}");
    assert!(output.join(GROUP_FILE).is_file());
}
