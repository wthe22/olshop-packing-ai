//! Copying pages: copied pages keep their page count and text.

use crate::common;

use packing_pdf::{read, write};
use testkit::testdata;

#[test]
fn copies_pages_unchanged() {
    let pdfium = common::bind();
    let source = testdata("labels-slip.pdf");
    let files = read::open_all(&pdfium, std::slice::from_ref(&source)).expect("open source");
    assert_eq!(files[0].pages, 24);

    // First, second and last page (the last carries the slip table).
    let pages = vec![(0usize, 0usize), (0, 1), (0, 23)];
    let out = common::temp_path("copy");
    write::Joined::of(&pdfium, &files)
        .and_then(|joined| joined.copy_pages(&pages, &out))
        .expect("copy pages");

    let copied = read::open(&pdfium, &out).expect("open the copy");
    assert_eq!(copied.pages, pages.len());
    for (index, &(file, page)) in pages.iter().enumerate() {
        let original = files[file]
            .page_text(page, &testkit::bundled_workflows())
            .expect("original text");
        let copy = copied
            .page_text(index, &testkit::bundled_workflows())
            .expect("copy text");
        assert_eq!(original.text, copy.text, "page {index} text differs");
        assert_eq!(original.runs, copy.runs, "page {index} runs differ");
    }
    let size = std::fs::metadata(&out).expect("copy written").len();
    eprintln!("copied {} pages -> {} bytes", pages.len(), size);
    let _ = std::fs::remove_file(&out);
}

#[test]
fn keeps_any_page_order_and_shares_resources() {
    let pdfium = common::bind();
    let source = testdata("labels-slip.pdf");
    let files =
        read::open_all(&pdfium, &[source.clone(), source.clone()]).expect("open sources twice");
    // Every page of both files, interleaved and backwards.
    let pages: Vec<(usize, usize)> = (0..24).rev().flat_map(|p| [(1, p), (0, p)]).collect();
    let out = common::temp_path("copy-order");
    write::Joined::of(&pdfium, &files)
        .and_then(|joined| joined.copy_pages(&pages, &out))
        .expect("copy pages");

    let copied = read::open(&pdfium, &out).expect("open the copy");
    assert_eq!(copied.pages, pages.len());
    for (index, &(file, page)) in pages.iter().enumerate() {
        let original = files[file]
            .page_text(page, &testkit::bundled_workflows())
            .expect("original text");
        let copy = copied
            .page_text(index, &testkit::bundled_workflows())
            .expect("copy text");
        assert_eq!(original.text, copy.text, "page {index} text differs");
    }
    // Page-by-page import made every page carry its own font copy; one import keeps the
    // output near the size of the sources.
    let size = std::fs::metadata(&out).expect("copy written").len();
    let source_size = std::fs::metadata(&source).expect("source").len();
    assert!(
        size < 3 * source_size,
        "{size} bytes from 2 x {source_size}"
    );
    let _ = std::fs::remove_file(&out);
}

#[test]
fn copies_pages_into_memory() {
    let pdfium = common::bind();
    let source = testdata("labels-slip.pdf");
    let files = read::open_all(&pdfium, &[source]).expect("open source");
    let bytes = write::copy_pages_to_bytes(&pdfium, &files[0], &[6, 8]).expect("copy");
    let out = common::temp_path("copy-bytes");
    std::fs::write(&out, &bytes).expect("keep the copy");

    let copied = read::open(&pdfium, &out).expect("open the copy");
    let workflows = testkit::bundled_workflows();
    let text = |file: &read::OpenedFile<'_>, page| file.page_text(page, &workflows).unwrap().text;
    assert_eq!(copied.pages, 2);
    assert_eq!(text(&copied, 0), text(&files[0], 6));
    assert_eq!(text(&copied, 1), text(&files[0], 8));

    for (pages, why) in [
        (&[][..], "no pages to copy"),
        (&[24][..], "page 25 does not exist (24 pages)"),
    ] {
        let error = write::copy_pages_to_bytes(&pdfium, &files[0], pages).unwrap_err();
        assert!(error.to_string().contains(why), "{error}");
    }
    let _ = std::fs::remove_file(&out);
}

#[test]
fn a_file_not_open_and_a_pdf_that_cannot_be_written_are_named() {
    let pdfium = common::bind();
    let source = testdata("labels-slip.pdf");
    let files = read::open_all(&pdfium, std::slice::from_ref(&source)).expect("open source");
    let joined = write::Joined::of(&pdfium, &files).expect("join the source");
    let out = common::temp_path("copy-refused")
        .join("not there")
        .join("1-A.pdf");

    let not_open = joined.copy_pages(&[(1, 0)], &out).unwrap_err().to_string();
    assert_eq!(not_open, "page refers to file 1, but only 1 files are open");
    let unwritten = joined.copy_pages(&[(0, 0)], &out).unwrap_err().to_string();
    assert!(unwritten.contains("1-A.pdf"), "{unwritten}");
}
