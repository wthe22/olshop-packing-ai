//! The verifier on a batch's save: a right set passes; an input, a ledger, an order, a batch
//! number or a group PDF that is not what the date's files say is found, and so is a shop under two
//! accounts of `config.toml` and a new `day.toml` that does not read; a summary saved on request
//! that prints other counts is found; pages left out as not read close the ledger.

pub mod common;

use std::fs;
use std::num::NonZeroUsize;
use std::path::Path;

use common::{
    Files, Folder, GROUP_FILE, accounts, draw_on, group_pdf, has, input_sha, right_summary,
    summary_pdf, testdata,
};
use lopdf::{Document, Object};
use packing_verify::{
    Account, BatchCheck, BatchSummaryCheck, DOUBLED, Findings, MISSING, NO_INPUT, ORDER_ID_TWICE,
    OTHER_ORDER_OF_PAGES, is_reprint_of, page_digests, verify_batch, verify_batch_summary,
};

/// Where a save left the batch's input, and its bytes.
#[derive(Clone, Copy, Debug)]
enum Input {
    InDate,
    InWork,
    Changed,
    Missing,
}

/// A save as the store leaves it before the commit: the input stored, `current` the date's files
/// (none: an empty date), and the working folder holding the outputs and `new`, the files of
/// `batch`.
struct Save<'a> {
    batch: u8,
    current: Option<Files>,
    new: Files,
    group: &'a [u32],
    /// The group PDF's last page draws a little more than its source.
    foreign: bool,
    accounts: Vec<Account>,
    input: Input,
}

impl Save<'_> {
    fn right() -> Self {
        Save {
            batch: 1,
            current: None,
            new: Files::of(1),
            group: &[1, 2, 3, 6],
            foreign: false,
            accounts: accounts(),
            input: Input::InDate,
        }
    }

    fn verify(&self, tag: &str) -> Findings {
        let folder = Folder::new(tag);
        folder.store_input();
        let name = format!("1 Input 01 {}.pdf", &input_sha()[..12]);
        let stored = folder.date().join(&name);
        match self.input {
            Input::InDate => {}
            Input::InWork => fs::rename(&stored, folder.work().join(&name)).unwrap(),
            Input::Changed => {
                let mut bytes = fs::read(&stored).unwrap();
                bytes.extend_from_slice(b"\n% changed\n");
                fs::write(&stored, bytes).unwrap();
            }
            Input::Missing => fs::remove_file(&stored).unwrap(),
        }
        if let Some(current) = &self.current {
            current.write(&folder.date());
        }
        self.new.write(&folder.work());
        let group = folder.work().join(GROUP_FILE);
        group_pdf(&group, self.group);
        if self.foreign {
            draw_on(&group, self.group.len() as u32);
        }
        verify_batch(&BatchCheck {
            date_dir: &folder.date(),
            work_dir: &folder.work(),
            batch: self.batch,
            accounts: &self.accounts,
        })
    }
}

#[test]
fn a_set_that_is_what_its_files_say_has_no_finding() {
    let findings = Save::right().verify("right");
    assert!(findings.is_clean(), "{findings:?}");
}

#[test]
fn an_input_is_read_from_the_working_folder_and_one_changed_or_missing_is_found() {
    let cases = [
        (Input::InWork, None),
        (
            Input::Changed,
            Some("labels-repeat-1.pdf has changed since it was saved"),
        ),
        (
            Input::Missing,
            Some("the input PDF labels-repeat-1.pdf is not in the data folder"),
        ),
    ];
    for (input, finding) in cases {
        let findings = Save {
            input,
            ..Save::right()
        }
        .verify(&format!("input-{input:?}"));
        match finding {
            None => assert!(
                findings.errors.is_empty() && findings.warnings.is_empty(),
                "{input:?}: {findings:?}"
            ),
            Some(text) => assert!(has(&findings, text), "{input:?}: {findings:?}"),
        }
    }
}

#[test]
fn a_wrong_page_of_a_group_pdf_is_found() {
    let cases: [(&str, &[u32], &str); 5] = [
        ("doubled", &[1, 2, 2, 6], "is in the output PDFs 2 times"),
        ("missing", &[1, 2, 3], "is in no output PDF"),
        ("short", &[1, 2, 3], "has 3 pages, but its orders have 4"),
        // Order 102's second copy prints what its first does: written instead of page 6, it is a
        // doubled page, and page 6 is missing.
        (
            "left-out copy",
            &[1, 2, 3, 4],
            "is in the output PDFs 2 times",
        ),
        ("swapped", &[2, 3, 1, 6], "not in the printing order"),
    ];
    for (what, pages, finding) in cases {
        let findings = Save {
            group: pages,
            ..Save::right()
        }
        .verify(what);
        assert!(has(&findings, finding), "{what}: {findings:?}");
        if what == "swapped" {
            assert!(findings.errors.is_empty(), "a warning alone: {findings:?}");
            let warning = &findings.warnings[0];
            assert_eq!(
                (warning.kind, warning.group.as_deref()),
                (OTHER_ORDER_OF_PAGES, Some("Z"))
            );
        }
    }
    let foreign = Save {
        foreign: true,
        ..Save::right()
    }
    .verify("foreign");
    assert!(
        has(
            &foreign,
            "1-Z Lainnya x3.pdf page 4 is not a page of any input PDF"
        ),
        "{foreign:?}"
    );
    assert!(
        has(
            &foreign,
            "page 6 of labels-repeat-1.pdf (order 580000000000000103) is in no output PDF"
        ),
        "{foreign:?}"
    );
}

/// `pages` with `id` as another Order ID of its first label.
fn with_other_id(pages: &str, id: &str) -> String {
    let (head, rows) = pages.split_once('\n').unwrap();
    let (first, rest) = rows.split_once('\n').unwrap();
    let head = head.replace(",schema:1.0", ",other_order_ids,schema:1.1");
    format!("{head}\n{first}{id},\n{rest}")
}

#[test]
fn files_that_do_not_add_up_are_found_each_by_its_type() {
    type Tamper = fn(&mut Files);
    let cases: [(&str, Tamper, &str, &str); 10] = [
        (
            "a page in no copy",
            |f| f.without_page(4),
            "page 4 of labels-repeat-1.pdf is in no output PDF, and was not left out",
            MISSING,
        ),
        (
            "a page in two copies",
            |f| {
                f.pages
                    .push_str("1,6,1,,,580000000000000104,1,,,,,,,,,,,\n")
            },
            "belongs to 2 orders: ",
            DOUBLED,
        ),
        (
            "an order twice",
            |f| f.pages = f.pages.replace("580000000000000103", "580000000000000101"),
            "is in the output PDFs twice",
            ORDER_ID_TWICE,
        ),
        (
            "an order on its own label and on another's",
            |f| f.pages = with_other_id(&f.pages, "580000000000000103"),
            "order 580000000000000103 is in the output PDFs twice",
            ORDER_ID_TWICE,
        ),
        (
            "a repeat kept nowhere",
            |f| {
                f.pages = f
                    .pages
                    .replace("1,4,1,,,580000000000000102", "1,4,1,,,580000000000000104")
            },
            "left out as a repeat, but no other copy of it is in an output PDF",
            MISSING,
        ),
        (
            "a repeat left out whole but written",
            |f| f.problems = f.problems.replace("\"repeat\"", "\"changed_copies\""),
            "is left out, but it is in an output PDF",
            DOUBLED,
        ),
        (
            "saved earlier in no batch",
            |f| f.problems = f.problems.replace("\"repeat\"", "\"saved_earlier\""),
            "left out as already saved, but no other batch has it",
            DOUBLED,
        ),
        (
            "an input changed",
            |f| f.day = f.day.replace("page_count = 6", "page_count = 7"),
            "has 6 pages, but had 7 when it was saved",
            NO_INPUT,
        ),
        (
            "an order of no group PDF",
            |f| f.pages = f.pages.replace("1,6,1,Z,4,", "1,6,1,Y,1,"),
            "is in group Y, which has no group PDF",
            MISSING,
        ),
        (
            "a new day.toml that does not read",
            |f| f.day = f.day.replace("schema = \"4.1\"", "schema = "),
            "day.toml cannot be read",
            MISSING,
        ),
    ];
    for (what, tamper, finding, kind) in cases {
        let mut save = Save::right();
        tamper(&mut save.new);
        let findings = save.verify(&what.replace(' ', "-"));
        let found = findings.errors.iter().find(|f| f.text.contains(finding));
        assert_eq!(found.map(|f| f.kind), Some(kind), "{what}: {findings:?}");
    }
}

#[test]
fn a_batch_number_and_the_other_live_batches_are_checked() {
    let skips = Save {
        batch: 2,
        new: Files::of(2),
        ..Save::right()
    }
    .verify("skips");
    assert!(
        has(
            &skips,
            "batch 2 is not the next batch: this date has no batch"
        ),
        "{skips:?}"
    );
    let taken = Save {
        batch: 1,
        current: Some(Files::of(2)),
        ..Save::right()
    }
    .verify("taken");
    let number = "batch 1 is not the next batch: the newest batch of this date is batch 2";
    assert!(has(&taken, number), "{taken:?}");
    let amend = Save {
        current: Some(Files::of(1)),
        ..Save::right()
    }
    .verify("amend");
    assert!(amend.is_clean(), "an amend of the newest: {amend:?}");
    let again = Save {
        batch: 2,
        current: Some(Files::of(1)),
        new: Files::of(2),
        ..Save::right()
    }
    .verify("again");
    assert!(
        has(
            &again,
            "order 580000000000000101 is saved in batch 1 already"
        ),
        "{again:?}"
    );
    // The owner saved an order again whose shipping changed: its label differs from batch 1's.
    let mut changed = Files::of(2);
    changed.pages = changed
        .pages
        .replace("jnt-express,JY0000000101", "idx,TKP0000000301");
    let saved_again = Save {
        batch: 2,
        current: Some(Files::of(1)),
        new: changed,
        ..Save::right()
    }
    .verify("saved again");
    assert!(
        !has(
            &saved_again,
            "order 580000000000000101 is saved in batch 1 already"
        ),
        "{saved_again:?}"
    );
    assert!(has(
        &saved_again,
        "order 580000000000000102 is saved in batch 1 already"
    ));
    // An order of batch 1 printed again on the label of another order.
    let mut joined = Files::of(2);
    joined.pages = joined
        .pages
        .replace("000000000000101", "000000000000301")
        .replace("JY0000000101", "JY0000000301");
    joined.pages = with_other_id(&joined.pages, "580000000000000101");
    let joined = Save {
        batch: 2,
        current: Some(Files::of(1)),
        new: joined,
        ..Save::right()
    }
    .verify("joined");
    assert!(
        has(
            &joined,
            "order 580000000000000101 is saved in batch 1 already"
        ),
        "{joined:?}"
    );
    for (schema, says) in [
        ("4.1", "label-pages.csv cannot be read"),
        ("4.0", "\\pages.csv cannot be read"),
    ] {
        let mut broken = Files::of(1);
        broken.day = broken.day.replace("\"4.1\"", &format!("\"{schema}\""));
        broken.pages = "pdf_id\n".into();
        let current = Save {
            current: Some(broken),
            ..Save::right()
        }
        .verify(&format!("current-broken-{schema}"));
        assert!(has(&current, says), "{current:?}");
    }
}

#[test]
fn a_missing_new_day_toml_is_found() {
    let folder = Folder::new("no-partial");
    let findings = verify_batch(&BatchCheck {
        date_dir: &folder.date(),
        work_dir: &folder.work(),
        batch: 1,
        accounts: &[],
    });
    assert!(has(&findings, "day.toml was not written"), "{findings:?}");
}

#[test]
fn a_summary_that_prints_other_counts_is_found() {
    let mut wrong = right_summary();
    wrong[0] = "3 orders - 4 units - 1 groups".into();
    let mut no_group = right_summary();
    no_group.remove(4);
    let mut other_units = right_summary();
    other_units[4] = "Z  Lainnya - 3 labels - 4 units".into();
    let cases = [
        ("summary-counts", wrong, "orders, units and groups"),
        ("summary-group", no_group, GROUP_FILE),
        ("summary-units", other_units, GROUP_FILE),
    ];
    for (tag, summary, finding) in cases {
        let folder = Folder::new(tag);
        Files::of(1).write(&folder.date());
        let path = folder.date().join("saved summary.pdf");
        summary_pdf(&path, &summary);
        let findings = verify_batch_summary(&BatchSummaryCheck {
            date_dir: &folder.date(),
            batch: 1,
            account: None,
            accounts: &accounts(),
            path: &path,
        });
        assert!(has(&findings, finding), "{tag}: {findings:?}");
    }
}

#[test]
fn a_summary_counts_both_orders_of_a_label_in_its_header_and_the_label_in_its_group() {
    let folder = Folder::new("summary-two-orders");
    let mut files = Files::of(1);
    files.pages = with_other_id(&files.pages, "580000000000000109");
    files.write(&folder.date());
    let path = folder.date().join("saved summary.pdf");
    let check = |lines: &[String]| {
        summary_pdf(&path, lines);
        verify_batch_summary(&BatchSummaryCheck {
            date_dir: &folder.date(),
            batch: 1,
            account: None,
            accounts: &accounts(),
            path: &path,
        })
    };
    let mut lines = right_summary();
    let labels_only = check(&lines);
    assert!(
        has(&labels_only, "[3, 3, 1], but [4, 3, 1] are saved"),
        "{labels_only:?}"
    );
    lines[0] = "4 orders - 3 units - 1 groups - printed 09:12".into();
    let right = check(&lines);
    assert!(right.is_clean(), "{right:?}");
}

#[test]
fn a_shop_two_accounts_list_is_found() {
    let mut accounts = accounts();
    accounts[1].shops.push("toko  ALFA".into());
    let findings = Save {
        accounts,
        ..Save::right()
    }
    .verify("two-accounts");
    assert!(
        has(&findings, "is in 2 accounts: Toko Alfa, Toko Beta"),
        "{findings:?}"
    );
}

/// Pages 4 and 5 left out as pages the reader could not read, not as a repeat of order 102.
fn left_out_unread(files: &mut Files) {
    files.without_page(4);
    files.without_page(5);
    let rows: Vec<&str> = files.pages.lines().collect();
    let mut rows: Vec<String> = rows.iter().map(|row| row.to_string()).collect();
    rows.insert(4, "1,4,1,,,,,,,,,,,,,,,".into());
    rows.insert(5, "1,5,1,,,,,,,,,,,,,,,".into());
    files.pages = format!("{}\n", rows.join("\n"));
    files.problems = ["4", "5"]
        .map(|page| format!("\n[[pages]]\npdf_id = 1\npage = {page}\n\n[[pages.problems]]\ntype = \"not_a_label\"\n"))
        .concat();
    files.problems.insert_str(0, "schema = \"1.0\"\n");
}

#[test]
fn pages_left_out_as_not_read_close_the_ledger_and_count_as_left_out() {
    let mut save = Save::right();
    left_out_unread(&mut save.new);
    let findings = save.verify("unread-pages");
    assert!(findings.is_clean(), "{findings:?}");

    let mut summary = right_summary();
    summary[3] =
        "6 pages read = 4 written + 2 left out (0 repeats, 0 saved earlier, 2 not read)".into();
    let mut miscounted = summary.clone();
    miscounted[3] = "6 pages read = 4 written + 0 left out (0 repeats, 0 saved earlier)".into();
    for (tag, summary, clean) in [
        ("unread-summary", summary, true),
        ("unread-miscounted", miscounted, false),
    ] {
        let folder = Folder::new(tag);
        let mut files = Files::of(1);
        left_out_unread(&mut files);
        files.write(&folder.date());
        let path = folder.date().join("saved summary.pdf");
        summary_pdf(&path, &summary);
        let findings = verify_batch_summary(&BatchSummaryCheck {
            date_dir: &folder.date(),
            batch: 1,
            account: None,
            accounts: &accounts(),
            path: &path,
        });
        assert_eq!(findings.is_clean(), clean, "{tag}: {findings:?}");
        assert_eq!(
            has(&findings, "pages read, written and left out"),
            !clean,
            "{tag}: {findings:?}"
        );
    }
}

#[test]
fn a_page_has_one_digest_however_it_is_stored() {
    let folder = Folder::new("digest");
    let stored = folder.work().join("stored.pdf");
    group_pdf(&stored, &[1, 2, 3, 4, 5, 6]);
    let input = testdata(common::INPUT);
    let original = page_digests(&input).unwrap();
    assert_eq!(page_digests(&stored).unwrap(), original, "recompressed");
    let distinct: std::collections::BTreeSet<u64> = original.iter().copied().collect();
    assert_eq!(distinct.len(), 4, "order 102's two copies print the same");

    // PDFium writes a real 1.0 as 1, and the page tree may hold an attribute for its pages.
    let mut doc = Document::load(&input).unwrap();
    let first = doc.get_pages()[&1];
    let page = doc.get_object_mut(first).unwrap().as_dict_mut().unwrap();
    let media = page.get(b"MediaBox").unwrap().clone();
    page.remove(b"MediaBox");
    let respelled: Vec<Object> = (media.as_array().unwrap().iter())
        .map(|n| Object::Integer(n.as_float().unwrap() as i64))
        .collect();
    let root = (doc.catalog().unwrap().get(b"Pages").unwrap())
        .as_reference()
        .unwrap();
    let tree = doc.get_object_mut(root).unwrap().as_dict_mut().unwrap();
    tree.set("MediaBox", respelled);
    let inherited = folder.work().join("inherited.pdf");
    doc.save(&inherited).unwrap();
    assert_eq!(page_digests(&inherited).unwrap()[0], original[0]);

    let changed = folder.work().join("changed.pdf");
    fs::copy(&input, &changed).unwrap();
    draw_on(&changed, 1);
    assert_ne!(
        page_digests(&changed).unwrap()[0],
        original[0],
        "draws more"
    );
}

#[test]
fn a_reprint_is_its_pages_and_no_other() {
    let folder = Folder::new("reprint");
    let copy = |name: &str, pages: &[u32]| {
        let path = folder.work().join(name);
        group_pdf(&path, pages);
        path
    };
    let input = testdata(common::INPUT);
    let asked = [1, 3].map(|page| NonZeroUsize::new(page).unwrap());
    let is = |path: &Path| is_reprint_of(&input, &asked, &fs::read(path).unwrap());
    assert!(is(&copy("right.pdf", &[1, 3])));
    assert!(!is(&copy("short.pdf", &[1])), "a page short");
    assert!(!is(&copy("more.pdf", &[1, 3, 6])), "a page more");
    assert!(!is(&copy("other.pdf", &[1, 6])), "another page");
    assert!(!is(&copy("turned.pdf", &[3, 1])), "the other way round");
    let foreign = copy("foreign.pdf", &[1, 3]);
    draw_on(&foreign, 2);
    assert!(!is(&foreign), "a page draws more");

    let past = [NonZeroUsize::new(99).unwrap()];
    assert!(!is_reprint_of(&input, &past, &fs::read(&input).unwrap()));
    assert!(!is_reprint_of(&input, &asked, b"no PDF"));
}

#[test]
fn an_output_page_that_is_not_the_pages_place_is_found() {
    let mut new = Files::of(1);
    new.pages = new.pages.replace(",Z,4,", ",Z,5,");
    let findings = Save {
        new,
        ..Save::right()
    }
    .verify("output-page");
    let text =
        "order 580000000000000103 is on page 4 of its group PDF, but label-pages.csv says page 5";
    assert!(has(&findings, text), "{findings:?}");
}

#[test]
fn an_input_of_the_batch_day_toml_does_not_describe_is_found() {
    let mut new = Files::of(1);
    new.day = new.day.replace("input_pdfs = [1]", "input_pdfs = [1, 2]");
    let findings = Save {
        new,
        ..Save::right()
    }
    .verify("input-not-described");
    assert!(
        has(&findings, "input PDF 2, which is not in day.toml"),
        "{findings:?}"
    );
}
