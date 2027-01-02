//! V2, the inputs as `day.toml` names them, and V5, each group PDF page by page: its page *k* must
//! have the digest of the source page `label-pages.csv` puts at *k*.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use lopdf::Document;
use sha2::{Digest, Sha256};

use crate::digest::{Digester, Unpacked};
use crate::record::{Batch, Group, Order};
use crate::{About, DOUBLED, Findings, MISSING, NO_INPUT, OTHER_ORDER_OF_PAGES, SPLIT_OVER_FILES};

/// The input of `date_dir` whose name holds ` Input ` and ends in a space and the first 12 characters
/// of `sha256`: how the store names an input past its batch and number. The bytes are what V2
/// checks, not the name.
fn input_file(dirs: &[&Path], sha256: &str) -> Option<PathBuf> {
    let end = format!(" {}.pdf", sha256.get(..12)?);
    dirs.iter().find_map(|dir| {
        let mut found: Vec<PathBuf> = fs::read_dir(dir)
            .ok()?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.contains(" Input ") && name.ends_with(&end))
            })
            .collect();
        found.sort();
        found.into_iter().next()
    })
}

/// Why a PDF's pages cannot be taken.
enum PdfProblem {
    Missing,
    NotPdf,
}

/// The page digests of an input, and whether its bytes are no longer the ones its SHA-256 names: a
/// changed input is only warned about, and its pages are compared as they are.
struct InputPages {
    digests: Vec<u64>,
    changed: bool,
}

/// The page digests of the input stored for `sha256`, the first of `dirs` that has one (V2).
fn input_pages(
    dirs: &[&Path],
    sha256: &str,
    unpacked: &Unpacked,
) -> Result<InputPages, PdfProblem> {
    let path = input_file(dirs, sha256).ok_or(PdfProblem::Missing)?;
    let bytes = fs::read(&path).map_err(|_| PdfProblem::Missing)?;
    let changed = format!("{:x}", Sha256::digest(&bytes)) != sha256;
    let doc = Document::load_mem(&bytes).map_err(|_| PdfProblem::NotPdf)?;
    Ok(InputPages {
        digests: Digester::new(&doc, unpacked).pages(),
        changed,
    })
}

/// The page digests of each input of a batch, by `PdfID`, and the streams unpacked for them, which its group
/// PDFs hold again.
pub(crate) struct Inputs {
    pages: BTreeMap<u8, Vec<u64>>,
    unpacked: Unpacked,
}

/// The inputs of the batch, after V2.
pub(crate) fn check_inputs(batch: &Batch, dirs: &[&Path], findings: &mut Findings) -> Inputs {
    for pdf in &batch.inputs_unknown {
        let text = format!(
            "batch {} uses input PDF {pdf}, which is not in day.toml",
            batch.id
        );
        findings.error(MISSING, About::Batch, text);
    }
    let unpacked = Unpacked::default();
    let mut digests = BTreeMap::new();
    for input in &batch.inputs {
        let about = About::Input(input.pdf);
        let changed = |findings: &mut Findings, why: &str| {
            let text = format!("the input PDF {} {why}", input.filename);
            findings.error(NO_INPUT, about, text);
        };
        let pages = match input_pages(dirs, &input.sha256, &unpacked) {
            Ok(InputPages { digests, changed }) => {
                if changed {
                    let text = format!(
                        "the input PDF {} has changed since it was saved, and is used as it is",
                        input.filename
                    );
                    findings.warning(NO_INPUT, about, text);
                }
                digests
            }
            Err(PdfProblem::Missing) => {
                changed(findings, "is not in the data folder");
                continue;
            }
            Err(PdfProblem::NotPdf) => {
                changed(findings, "cannot be read as a PDF");
                continue;
            }
        };
        if pages.len() != input.page_count as usize {
            changed(
                findings,
                &format!(
                    "has {}, but had {} when it was saved",
                    counted_pages(pages.len()),
                    input.page_count
                ),
            );
        }
        digests.insert(input.pdf, pages);
    }
    Inputs {
        pages: digests,
        unpacked,
    }
}

/// `1 page`, `5 pages`.
fn counted_pages(count: usize) -> String {
    let word = if count == 1 { "page" } else { "pages" };
    format!("{count} {word}")
}

/// A source page `label-pages.csv` puts in a group PDF.
struct Due {
    output: usize,
    position: usize,
    pdf: u8,
    page: u16,
    order: String,
}

/// Which group PDFs [`check_group_pdfs`] compares: every one, a missing one a finding; or only those
/// in the folder, as reading labels again does: the records are what it fixes, and a group PDF
/// deleted is written again from them when asked.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum GroupPdfs {
    Every,
    Present,
}

pub(crate) fn check_group_pdfs(
    batch: &Batch,
    inputs: &Inputs,
    output_dir: &Path,
    which: GroupPdfs,
    findings: &mut Findings,
) {
    let groups = &batch.groups;
    for order in &batch.orders {
        if !groups.iter().any(|group| group.code == order.group) {
            let text = format!(
                "order {} is in group {}, which has no group PDF",
                order.order_id, order.group
            );
            findings.error(MISSING, About::Group(&order.group), text);
        }
    }
    let mut due: BTreeMap<u64, Vec<Due>> = BTreeMap::new();
    let mut found: BTreeMap<u64, Vec<(usize, usize)>> = BTreeMap::new();
    for (index, group) in groups.iter().enumerate() {
        let path = output_dir.join(&group.file);
        if which == GroupPdfs::Present && !path.is_file() {
            continue;
        }
        let mut position = 0;
        for order in batch.orders.iter().filter(|o| o.group == group.code) {
            check_place(order, position + 1, findings);
            for page in order.page_start..=order.page_end {
                let digest = inputs
                    .pages
                    .get(&order.pdf)
                    .and_then(|pages| pages.get((page as usize).checked_sub(1)?));
                if let Some(digest) = digest {
                    due.entry(*digest).or_default().push(Due {
                        output: index,
                        position,
                        pdf: order.pdf,
                        page,
                        order: order.order_id.clone(),
                    });
                }
                position += 1;
            }
        }
        for (position, digest) in check_output(
            group,
            position,
            output_pages(&path, &inputs.unpacked),
            findings,
        )
        .into_iter()
        .enumerate()
        {
            found.entry(digest).or_default().push((index, position));
        }
    }
    let source_of: BTreeMap<u64, (u8, u16)> = inputs
        .pages
        .iter()
        .flat_map(|(pdf, pages)| {
            pages
                .iter()
                .enumerate()
                .map(move |(at, digest)| (*digest, (*pdf, at as u16 + 1)))
        })
        .collect();
    let name = |pdf: u8| crate::ledger::input_name(batch, pdf);
    let place = |(output, position): (usize, usize)| {
        format!("{} page {}", groups[output].file, position + 1)
    };
    let on = |output: usize| About::Group(&groups[output].code);
    let mut reordered: BTreeSet<usize> = BTreeSet::new();
    let mut wrong: BTreeSet<usize> = BTreeSet::new();
    let digests: BTreeSet<u64> = due.keys().chain(found.keys()).copied().collect();
    for digest in digests {
        let expected = due.get(&digest).map(Vec::as_slice).unwrap_or_default();
        let actual = found.get(&digest).map(Vec::as_slice).unwrap_or_default();
        let Some(first) = expected.first() else {
            for &at in actual {
                wrong.insert(at.0);
                let text = match source_of.get(&digest) {
                    Some((pdf, page)) => format!(
                        "{} is page {page} of {}, which does not belong there",
                        place(at),
                        name(*pdf)
                    ),
                    None => format!("{} is not a page of any input PDF", place(at)),
                };
                findings.error(DOUBLED, on(at.0), text);
            }
            continue;
        };
        let what = format!(
            "page {} of {} (order {})",
            first.page,
            name(first.pdf),
            first.order
        );
        if actual.is_empty() {
            findings.error(
                MISSING,
                on(first.output),
                format!("{what} is in no output PDF"),
            );
        } else if actual.len() != expected.len() {
            let places: Vec<String> = actual.iter().map(|&at| place(at)).collect();
            let text = format!(
                "{what} is in the output PDFs {} times: {}",
                actual.len(),
                places.join(", ")
            );
            let kind = if actual.len() > expected.len() {
                DOUBLED
            } else {
                MISSING
            };
            findings.error(kind, on(actual[0].0), text);
            wrong.extend(actual.iter().map(|at| at.0));
        } else {
            let mut due_outputs: Vec<usize> = expected.iter().map(|d| d.output).collect();
            let mut found_outputs: Vec<usize> = actual.iter().map(|at| at.0).collect();
            due_outputs.sort_unstable();
            found_outputs.sort_unstable();
            if due_outputs != found_outputs {
                let text = format!(
                    "{what} is in {}, but belongs in {}",
                    place(actual[0]),
                    groups[first.output].file
                );
                findings.error(SPLIT_OVER_FILES, on(actual[0].0), text);
                wrong.extend(found_outputs);
            } else if expected
                .iter()
                .zip(actual)
                .any(|(due, at)| (due.output, due.position) != *at)
            {
                reordered.extend(found_outputs);
            }
        }
    }
    for output in reordered.difference(&wrong) {
        let text = format!(
            "{}: every page is there, but not in the printing order",
            groups[*output].file
        );
        findings.warning(OTHER_ORDER_OF_PAGES, on(*output), text);
    }
}

/// Whether `label-pages.csv` puts `order` on the pages of its group PDF from `place` on, where the orders
/// before it leave it: a reprint of one order takes them from there.
fn check_place(order: &Order, place: usize, findings: &mut Findings) {
    let wrong =
        (order.output_pages.iter().zip(place..)).find(|(said, at)| usize::from(**said) != *at);
    if let Some((said, at)) = wrong {
        let text = format!(
            "order {} is on page {at} of its group PDF, but label-pages.csv says page {said}",
            order.order_id
        );
        findings.warning(OTHER_ORDER_OF_PAGES, About::Group(&order.group), text);
    }
}

fn output_pages(path: &Path, unpacked: &Unpacked) -> Result<Vec<u64>, PdfProblem> {
    if !path.is_file() {
        return Err(PdfProblem::Missing);
    }
    let doc = Document::load(path).map_err(|_| PdfProblem::NotPdf)?;
    Ok(Digester::new(&doc, unpacked).pages())
}

/// The digests of a group PDF's pages, after their count is checked against `due`, the pages its orders
/// give.
fn check_output(
    group: &Group,
    due: usize,
    pages: Result<Vec<u64>, PdfProblem>,
    findings: &mut Findings,
) -> Vec<u64> {
    let (file, about) = (&group.file, About::Group(&group.code));
    let pages = match pages {
        Ok(pages) => pages,
        Err(problem) => {
            let why = match problem {
                PdfProblem::Missing => "was not written",
                PdfProblem::NotPdf => "cannot be read as a PDF",
            };
            findings.error(MISSING, about, format!("{file} {why}"));
            return Vec::new();
        }
    };
    if pages.len() != due {
        let text = format!(
            "{file} has {}, but its orders have {due}",
            counted_pages(pages.len())
        );
        let kind = if pages.len() > due { DOUBLED } else { MISSING };
        findings.error(kind, about, text);
    }
    pages
}
