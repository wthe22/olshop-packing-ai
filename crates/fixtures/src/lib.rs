//! The made-up label fixtures of `testdata/` and their answers. The pages are drawn the way the
//! downloads are made — one character per text object — and each answer is written from the same
//! orders, never by reading the pages: this crate uses no other crate of the workspace and no
//! PDFium.

mod answer;
mod draw;
mod metrics;
mod orders;
mod pdf;

use std::fs;
use std::path::Path;

/// The files this crate writes, in the order it writes them.
pub const FILES: [&str; 10] = [
    "labels-slip.pdf",
    "labels-plain.pdf",
    "expected-labels.json",
    "labels-repeat-1.pdf",
    "labels-repeat-2.pdf",
    "expected-repeat.json",
    // `labels-repeat-2.pdf` printed again in the reverse order: the same orders, other bytes.
    "labels-reprint.pdf",
    // Order 103 of `labels-repeat-1.pdf` and `-2.pdf` printed again after its shipping changed.
    "labels-changed.pdf",
    // A page of each kind the reader cannot place or read whole, for the read's questions.
    "labels-problems.pdf",
    // One label for two orders, its next page naming the second.
    "labels-two-orders.pdf",
];

/// Write the fixtures and their answers into `dir`.
pub fn write_all(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let slip = orders::slip_labels();
    let plain = orders::plain_labels();
    let repeat = orders::repeat_inputs();
    let pdfs = [
        (FILES[0], pages(&slip)),
        (FILES[1], pages(&plain)),
        (FILES[3], pages(&repeat[0])),
        (FILES[4], pages(&repeat[1])),
        (FILES[6], pages(repeat[1].iter().rev())),
        (FILES[7], pages(&repeat[2])),
    ];
    for (name, drawn) in &pdfs {
        pdf::write(&dir.join(name), drawn)?;
    }
    pdf::write(&dir.join(FILES[8]), &problem_pages())?;
    let (label, other) = orders::two_orders();
    pdf::write(&dir.join(FILES[9]), &draw::two_order_pages(&label, &other))?;
    let all: Vec<&orders::Label> = slip.iter().chain(&plain).collect();
    fs::write(dir.join(FILES[2]), answer::expected_labels(&all))?;
    fs::write(
        dir.join(FILES[5]),
        answer::expected_repeat(&repeat[..2], &FILES[3..5]),
    )
}

/// The pages of `labels-problems.pdf`: a page of notes before any label, the problem labels, a
/// shop's packing list after the one with no slip, and the split label's slip after it.
fn problem_pages() -> Vec<draw::Page> {
    let labels = orders::problem_labels();
    let (split, rest) = labels.split_last().expect("problem labels");
    let mut drawn = vec![draw::loose_page(&["Catatan gudang", "Rak B, baris 2"])];
    drawn.extend(pages(rest));
    drawn.push(draw::loose_page(&[
        "Packing List",
        "Toko Contoh",
        "3 orders",
    ]));
    drawn.extend(draw::label_pages(split));
    drawn.push(draw::slip_page(&orders::split_slip(), &split.order_id));
    drawn
}

fn pages<'a>(labels: impl IntoIterator<Item = &'a orders::Label>) -> Vec<draw::Page> {
    labels.into_iter().flat_map(draw::label_pages).collect()
}
