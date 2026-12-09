//! The verifier on the changes past a save: a reprint, a restored output and an account's summary,
//! each right and broken.

pub mod common;

use std::fs;
use std::path::Path;

use common::{
    DATE, Files, Folder, GROUP_FILE, SUMMARY_FILE, accounts, group_pdf, has, right_summary,
    summary_pdf,
};
use packing_verify::{
    Account, BatchSummaryCheck, Findings, ReprintCheck, ReprintSource, RestoreCheck,
    verify_batch_summary, verify_reprint, verify_restore,
};

const REPRINT_FILE: &str = "Reprint 1 x2.pdf";
const REPRINTED: [&str; 2] = ["580000000000000103", "580000000000000101"];

/// A reprint of orders 103 and 101, saved on `DATE`, into today's `.partial/`, its pages in
/// `order`; `today` is the TOML of the new `day.toml`'s reprints; `tamper` runs before the check.
fn verify_a_reprint(tag: &str, order: &[u32], today: &str, tamper: impl Fn(&Folder)) -> Findings {
    let folder = Folder::new(tag);
    folder.store_input();
    Files::of(1, "").write(&folder.date());
    Files::of(1, today).write(&folder.partial());
    group_pdf(&folder.partial().join(REPRINT_FILE), order);
    tamper(&folder);
    let orders: Vec<ReprintSource> = REPRINTED
        .map(|id| ReprintSource {
            order_id: id.into(),
            date: DATE.into(),
        })
        .into();
    verify_reprint(&ReprintCheck {
        data_dir: &folder.0,
        partial_dir: &folder.partial(),
        number: 1,
        orders: &orders,
    })
}

fn reprint_toml(ids: [&str; 2]) -> String {
    format!(
        "{{ number = 1, output_path = \"{REPRINT_FILE}\", order_ids = [\"{}\", \"{}\"] }}",
        ids[0], ids[1]
    )
}

#[test]
fn a_reprint_holds_exactly_its_orders_pages_in_their_order() {
    let named = reprint_toml(REPRINTED);
    let right = verify_a_reprint("reprint", &[6, 1], &named, |_| {});
    assert!(right.is_clean(), "{right:?}");

    let swapped = verify_a_reprint("reprint-swapped", &[1, 6], &named, |_| {});
    assert!(
        has(&swapped, "page 1 of Reprint 1 x2.pdf is not page 6"),
        "{swapped:?}"
    );
    let short = verify_a_reprint("reprint-short", &[6], &named, |_| {});
    assert!(has(&short, "is not in Reprint"), "{short:?}");
    assert!(has(&short, "has 1 pages, its orders give 2"), "{short:?}");
    let changed = verify_a_reprint("reprint-input", &[6, 1], &named, |folder| {
        for entry in fs::read_dir(folder.date()).unwrap() {
            let path = entry.unwrap().path();
            if path.to_string_lossy().contains(" Input ") {
                fs::write(path, b"not the labels").unwrap();
            }
        }
    });
    assert!(has(&changed, "has changed"), "{changed:?}");
    let other = reprint_toml([REPRINTED[1], REPRINTED[0]]);
    let misnamed = verify_a_reprint("reprint-named", &[6, 1], &other, |_| {});
    assert!(
        has(&misnamed, "the new day.toml names the orders"),
        "{misnamed:?}"
    );
    let none = verify_a_reprint("reprint-none", &[6, 1], "", |_| {});
    assert!(
        has(&none, "the new day.toml holds no reprint 1"),
        "{none:?}"
    );
    let unsaved = verify_a_reprint("reprint-unsaved", &[6, 1], &named, |folder| {
        let orders = folder.date().join("orders.csv");
        let text = fs::read_to_string(&orders).unwrap();
        fs::write(orders, text.replace(REPRINTED[1], "580000000000000999")).unwrap();
    });
    assert!(
        has(
            &unsaved,
            "order 580000000000000101 is not in the orders of 2026-10-08"
        ),
        "{unsaved:?}"
    );
}

/// The date holds batch 1; `file` is written again into `.partial/`.
fn verify_a_restore(tag: &str, file: &str, write: impl Fn(&Path)) -> Findings {
    let folder = Folder::new(tag);
    folder.store_input();
    Files::of(1, "").write(&folder.date());
    Files::of(1, "").write(&folder.partial());
    write(&folder.partial().join(file));
    verify_restore(&RestoreCheck {
        date_dir: &folder.date(),
        partial_dir: &folder.partial(),
        file,
    })
}

#[test]
fn a_restored_output_is_checked_as_at_the_save() {
    let group = verify_a_restore("restore-group", GROUP_FILE, |path| {
        group_pdf(path, &[1, 2, 3, 6])
    });
    assert!(group.is_clean(), "{group:?}");
    let summary = verify_a_restore("restore-summary", SUMMARY_FILE, |path| {
        summary_pdf(path, &right_summary())
    });
    assert!(summary.is_clean(), "{summary:?}");

    let missing = verify_a_restore("restore-missing", GROUP_FILE, |path| {
        group_pdf(path, &[1, 2, 6])
    });
    assert!(has(&missing, "is in no output"), "{missing:?}");
    let counts = verify_a_restore("restore-counts", SUMMARY_FILE, |path| {
        summary_pdf(path, &right_summary()[..3])
    });
    assert!(has(&counts, "prints no ledger"), "{counts:?}");
    let not_live = verify_a_restore("restore-not-live", "2-Z Lainnya x3.pdf", |path| {
        group_pdf(path, &[1, 2, 3, 6])
    });
    assert!(
        has(
            &not_live,
            "2-Z Lainnya x3.pdf is not an output of a live batch"
        ),
        "{not_live:?}"
    );
}

/// An account's summary of the date's batch `batch`, written from `lines` (none: not written).
fn account_summary(
    tag: &str,
    account: &str,
    accounts: &[Account],
    lines: Option<&[String]>,
    batch: u8,
) -> Findings {
    let folder = Folder::new(tag);
    Files::of(1, "").write(&folder.date());
    let path = folder
        .date()
        .join(format!("{batch} Summary - {account}.pdf"));
    if let Some(lines) = lines {
        summary_pdf(&path, lines);
    }
    verify_batch_summary(&BatchSummaryCheck {
        date_dir: &folder.date(),
        batch,
        account: Some(account),
        accounts,
        path: &path,
    })
}

#[test]
fn an_accounts_summary_counts_its_orders_and_the_whole_ledger() {
    let alfa = |tag: &str, lines: Option<&[String]>, batch: u8| {
        account_summary(tag, "Toko Alfa", &accounts(), lines, batch)
    };
    let right = alfa("account-right", Some(&alfa_right()), 1);
    assert!(right.is_clean(), "{right:?}");

    let folder = Folder::new("all-accounts");
    Files::of(1, "").write(&folder.date());
    let path = folder.date().join("saved summary.pdf");
    summary_pdf(&path, &right_summary());
    let all = verify_batch_summary(&BatchSummaryCheck {
        date_dir: &folder.date(),
        batch: 1,
        account: None,
        accounts: &accounts(),
        path: &path,
    });
    assert!(
        all.is_clean(),
        "the summary of all accounts counts every order: {all:?}"
    );

    let whole = alfa("account-whole", Some(&right_summary()), 1);
    assert!(
        has(&whole, "[3, 3, 1], the record says [2, 2, 1]"),
        "the summary of all accounts is not Toko Alfa's: {whole:?}"
    );
    let mut ledger = alfa_right();
    ledger[1] = "6 pages read = 3 written + 3 left out".into();
    let ledger = alfa("account-ledger", Some(&ledger), 1);
    assert!(has(&ledger, "ledger"), "{ledger:?}");
    let missing = alfa("account-missing", None, 1);
    assert!(has(&missing, "was not written"), "{missing:?}");
    let not_live = alfa("account-not-live", Some(&alfa_right()), 2);
    assert!(has(&not_live, "batch 2 is not live"), "{not_live:?}");

    let renamed = [Account {
        name: "Toko Alfa Baru".into(),
        shops: vec!["Toko Alfa".into()],
    }];
    let after = account_summary(
        "account-renamed",
        "Toko Alfa Baru",
        &renamed,
        Some(&alfa_right()),
        1,
    );
    assert!(
        after.is_clean(),
        "a renamed account counts its shop's orders: {after:?}"
    );
    let unlisted = account_summary(
        "account-none",
        "No account",
        &renamed,
        Some(&beta_right()),
        1,
    );
    assert!(
        unlisted.is_clean(),
        "No account counts the orders of no listed shop: {unlisted:?}"
    );
    let mut older = beta_right();
    older[0] = "1 orders - 1 units - 1 groups - printed 10:05".into();
    older[2] = "Z  Lainnya - 1 orders - 1 units".into();
    let older = account_summary("account-older", "No account", &renamed, Some(&older), 1);
    assert!(
        older.is_clean(),
        "a summary before 0.9.0-beta.2 counts one as 1 orders: {older:?}"
    );
}

/// Toko Alfa's summary of the batch: orders 101 and 102.
fn alfa_right() -> Vec<String> {
    vec![
        "2 orders - 2 units - 1 groups - printed 10:05".to_string(),
        "6 pages read = 4 written + 2 left out (2 repeats, 0 saved earlier)".into(),
        "Z  Lainnya - 2 orders - 2 units".into(),
    ]
}

/// Toko Beta's summary of the batch: order 103.
fn beta_right() -> Vec<String> {
    vec![
        "1 order - 1 unit - 1 group - printed 10:05".to_string(),
        "6 pages read = 4 written + 2 left out (2 repeats, 0 saved earlier)".into(),
        "Z  Lainnya - 1 order - 1 unit".into(),
    ]
}
