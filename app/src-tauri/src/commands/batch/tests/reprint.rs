//! The Reprint screen's PDF: the pages asked for of a group PDF, and nothing written.

use std::collections::BTreeMap;
use std::fs;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use packing_pdf::read::open;

use super::{AppState, DAY, GROUP_FILE, read, save, skipped, started};
use crate::commands::day::reprint::{orders_in, picture, reprint};

fn pages(numbers: &[usize]) -> Vec<NonZeroUsize> {
    let numbers = numbers.iter().copied();
    numbers.map(|n| NonZeroUsize::new(n).unwrap()).collect()
}

/// The files of the date folder with their bytes.
fn files_of(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let paths = fs::read_dir(folder).unwrap().map(|e| e.unwrap().path());
    let files = paths.filter(|path| path.is_file());
    files
        .map(|path| (path.clone(), fs::read(path).unwrap()))
        .collect()
}

/// The text of each page of a PDF.
fn texts_of(state: &AppState, path: PathBuf) -> Vec<String> {
    let read = move |pdfium: &_| {
        let file = open(pdfium, &path).unwrap();
        let rules = testkit::bundled_workflows();
        let pages = 0..file.pages;
        pages
            .map(|page| file.page_text(page, &rules).unwrap().text)
            .collect()
    };
    state
        .with_worker(|worker| worker.run(read))
        .unwrap()
        .unwrap()
}

#[test]
fn a_reprint_is_a_pdf_of_the_pages_asked_and_writes_nothing() {
    let Some((program, state, _guard)) = started("app-reprint") else {
        return skipped();
    };
    read(&state);
    save(&state);
    let folder = program.path().join("data").join(DAY);
    let before = files_of(&folder);

    let copy = program.path().join("copy.pdf");
    let bytes = reprint(&state, DAY, GROUP_FILE, &pages(&[2, 4])).unwrap();
    fs::write(&copy, bytes).unwrap();
    let whole = texts_of(&state, folder.join(GROUP_FILE));
    assert_eq!(texts_of(&state, copy), [whole[1].clone(), whole[3].clone()]);

    let past = reprint(&state, DAY, GROUP_FILE, &pages(&[whole.len() + 1])).unwrap_err();
    assert!(past.contains("does not exist"), "{past}");
    for file in ["9-Z Lainnya x1.pdf", "..\\1-Z Lainnya x4.pdf"] {
        assert!(reprint(&state, DAY, file, &pages(&[1])).is_err(), "{file}");
    }
    assert_eq!(files_of(&folder), before);
}

#[test]
fn a_page_is_found_by_its_order_and_drawn() {
    let Some((_program, state, _guard)) = started("app-reprint-find") else {
        return skipped();
    };
    read(&state);
    save(&state);
    let orders = orders_in(&state, DAY, GROUP_FILE).unwrap();
    assert_eq!(orders.len(), 4);
    let folder = state.with_data(|data| Ok(data.dir.join(DAY))).unwrap();
    let texts = texts_of(&state, folder.join(GROUP_FILE));
    let mut next = 1;
    for order in &orders {
        assert_eq!(order.first_page, next, "the pages follow each other");
        next = order.last_page + 1;
        let label = &texts[usize::from(order.first_page) - 1];
        assert!(label.contains(&order.order_id), "{order:?} on {label}");
        let tracking = order.tracking_id.as_deref().unwrap();
        assert!(label.contains(tracking), "{tracking} on {label}");
    }
    assert_eq!(
        usize::from(next),
        texts.len() + 1,
        "every page is some order's"
    );
    assert!(
        orders_in(&state, DAY, "9-Z Lainnya x1.pdf")
            .unwrap()
            .is_empty()
    );

    let draw = |page| picture(&state, DAY, GROUP_FILE, NonZeroUsize::new(page).unwrap()).unwrap();
    let first = draw(1).unwrap();
    assert!(first.starts_with("data:image/png;base64,"));
    assert_ne!(first, draw(2).unwrap());
    assert_eq!(draw(texts.len() + 1), None, "past the end");
}
