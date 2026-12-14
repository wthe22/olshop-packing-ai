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
pub const FILES: [&str; 8] = [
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
    let all: Vec<&orders::Label> = slip.iter().chain(&plain).collect();
    fs::write(dir.join(FILES[2]), answer::expected_labels(&all))?;
    fs::write(
        dir.join(FILES[5]),
        answer::expected_repeat(&repeat[..2], &FILES[3..5]),
    )
}

fn pages<'a>(labels: impl IntoIterator<Item = &'a orders::Label>) -> Vec<draw::Page> {
    labels.into_iter().flat_map(draw::label_pages).collect()
}
