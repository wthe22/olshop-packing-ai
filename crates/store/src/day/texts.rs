//! A [`Day`] as its six files' text: `day.toml` what the owner did, `label-pages.csv` a row for every
//! page, `order-contents.csv` the items, `problems.toml` what to take note of, `summary.toml` the
//! counts and `checksum.toml` the SHA-256 of the three before it.

use std::collections::BTreeMap;

use packing_engine::ids::PdfId;
use packing_engine::record::{BatchSaved, LeftOutReason, OrderContent, PageReason, SavedFinding};
use packing_engine::rules::SORT_RULE_SYNTAX;

use super::day_toml::{DAY_TOML_SCHEMA, GroupPdf, InputToml, PrintBatch, Root, SortRuleToml};
use super::label_pages_csv::{PageRow, RowValues};
use super::numbered::Numbered;
use super::problems_toml::{self, PROBLEMS_TOML_SCHEMA, PageProblems, Problem, VERIFIER_TYPES};
use super::seal::sealed;
use super::summary_toml::{self, BatchFacts, SUMMARY_TOML_SCHEMA, SummaryToml, content_id};
use super::{
    CHECKSUM_TOML, DAY_TOML, Day, LABEL_PAGES_CSV, ORDER_CONTENTS_CSV, PROBLEMS_TOML, SUMMARY_TOML,
    checksum_toml, contents_csv, label_pages_csv,
};
use crate::files::sha256_of_bytes;

/// The six files of a date, by name, in the order a change writes them: `day.toml` last.
pub(crate) fn texts(day: &Day) -> [(&'static str, String); 6] {
    let mut contents = Contents::of(day);
    let mut rows: BTreeMap<(u8, u16), PageRow> = BTreeMap::new();
    let mut problems = Problems::default();
    for (&batch, live) in &day.live {
        let saved = &live.saved;
        for input in &saved.inputs {
            for page in 1..=input.page_count {
                rows.insert(
                    (input.pdf.get(), page),
                    PageRow::blank(input.pdf, page, batch),
                );
            }
        }
        print_rows(saved, &live.content_ids, &mut rows);
        left_out_rows(saved, &mut contents, &mut rows);
        problems.of_batch(saved);
    }
    let summary = summary_of(day);
    let pages = label_pages_csv::text_of(rows.values());
    let contents = contents_csv::text_of(&contents.named);
    let problems = problems_toml::text_of(&problems.root());
    let checksum = checksum_toml::text_of(&[
        (LABEL_PAGES_CSV, &pages),
        (ORDER_CONTENTS_CSV, &contents),
        (PROBLEMS_TOML, &problems),
    ]);
    [
        (LABEL_PAGES_CSV, pages),
        (ORDER_CONTENTS_CSV, contents),
        (PROBLEMS_TOML, problems),
        (SUMMARY_TOML, summary_toml::text_of(&summary)),
        (CHECKSUM_TOML, checksum),
        (DAY_TOML, day_toml(day)),
    ]
}

/// The date's `summary.toml` as a change writes it, counted from its live batches.
pub(super) fn summary_of(day: &Day) -> SummaryToml {
    let mut problems = Problems::default();
    let mut batches = Vec::new();
    for (&batch, live) in &day.live {
        problems.of_batch(&live.saved);
        let facts = BatchFacts {
            saved: &live.saved,
            content_ids: &live.content_ids,
            left_out: &problems.left_out,
            problems: &problems.kinds,
        };
        batches.push((u16::from(batch.get()), summary_toml::batch_summary(&facts)));
    }
    SummaryToml {
        schema: SUMMARY_TOML_SCHEMA.to_string(),
        batches: Numbered(batches),
    }
}

/// `day.toml`, sealed.
fn day_toml(day: &Day) -> String {
    let mut rules: BTreeMap<u16, SortRuleToml> = BTreeMap::new();
    let mut batches = Vec::new();
    for (&batch, live) in &day.live {
        rules
            .entry(live.rule_id)
            .or_insert_with(|| SortRuleToml::from(&live.saved.sort_rule));
        let group_pdfs = (live.saved.outputs.iter())
            .filter_map(|output| {
                let code = output.group.clone()?;
                Some(GroupPdf {
                    press_print_time: live.sent.get(&code).cloned(),
                    is_printed: live.printed.contains(&code),
                    file_name: output.file.clone(),
                    code,
                })
            })
            .collect();
        batches.push((
            u16::from(batch.get()),
            PrintBatch {
                create_time: live.create_time.clone(),
                modify_time: live.modify_time.clone(),
                input_pdfs: live.saved.inputs.iter().map(|input| input.pdf).collect(),
                sort_rule_id: live.rule_id,
                group_pdfs,
            },
        ));
    }
    let root = Root {
        schema: DAY_TOML_SCHEMA.to_string(),
        sort_rule_syntax: Some(SORT_RULE_SYNTAX),
        date: day.date,
        input_pdfs: Numbered(
            (day.inputs.iter())
                .map(|(pdf, input)| {
                    (
                        u16::from(pdf.get()),
                        InputToml {
                            file_name: input.filename.clone(),
                            sha256: input.sha256.clone(),
                            page_count: input.page_count,
                        },
                    )
                })
                .collect(),
        ),
        sort_rules: Numbered(rules.into_iter().collect()),
        print_batches: Numbered(batches),
    };
    let body = toml::to_string(&root).expect("plain TOML");
    let seal = sha256_of_bytes(body.as_bytes());
    sealed(body, &seal)
}

/// Each printed order's rows: its group and output pages, the Order ID and part, its values on
/// part 1.
fn print_rows(saved: &BatchSaved, content_ids: &[u16], rows: &mut BTreeMap<(u8, u16), PageRow>) {
    let mut output_page: BTreeMap<&str, u16> = BTreeMap::new();
    for order in &saved.orders {
        let next = output_page.entry(order.group.as_str()).or_insert(1);
        for page in order.page_start..=order.page_end {
            let Some(row) = rows.get_mut(&(order.pdf.get(), page)) else {
                continue;
            };
            let part = page - order.page_start + 1;
            row.printed = Some((order.group.clone(), *next));
            let printed = order.other_ids.pages.get(&page).unwrap_or(&order.order_id);
            row.copy = Some((printed.clone(), part_of(part)));
            *next += 1;
            if part == 1 {
                let at = usize::from(order.content);
                row.values = RowValues {
                    shop: order.shop.clone(),
                    courier: order.courier.clone(),
                    tracking_id: order.tracking_id.clone(),
                    content_id: content_id(&saved.contents[at], content_ids[at]),
                    total_quantity: order.total_quantity,
                    ship_by_date: order.ship_by_date,
                    weight: grams(order.weight),
                    area: order.area.clone(),
                    other_order_ids: order.other_ids.ids.clone(),
                };
            }
        }
    }
}

/// Each copy left out's rows: in no group, its Order ID and part, what it read as on part 1.
fn left_out_rows(
    saved: &BatchSaved,
    contents: &mut Contents,
    rows: &mut BTreeMap<(u8, u16), PageRow>,
) {
    for left in &saved.left_out {
        for page in left.page_start..=left.page_end {
            let Some(row) = rows.get_mut(&(left.pdf.get(), page)) else {
                continue;
            };
            let part = page - left.page_start + 1;
            let printed = left.read.other_ids.pages.get(&page);
            row.copy = Some((printed.unwrap_or(&left.order_id).clone(), part_of(part)));
            if part == 1 {
                let read = &left.read;
                row.values = RowValues {
                    shop: read.shop.clone(),
                    courier: read.courier.clone(),
                    tracking_id: read.tracking_id.clone(),
                    content_id: contents.id_of(&read.content),
                    total_quantity: read.total_quantity,
                    ship_by_date: read.ship_by_date,
                    weight: grams(read.weight),
                    area: read.area.clone(),
                    other_order_ids: read.other_ids.ids.clone(),
                };
            }
        }
    }
}

fn part_of(part: u16) -> u8 {
    u8::try_from(part).unwrap_or(u8::MAX)
}

fn grams(weight: packing_engine::record::Weight) -> Option<u32> {
    match weight {
        packing_engine::record::Weight::Grams(grams) => Some(grams),
        packing_engine::record::Weight::NotPrinted => None,
    }
}

/// The date's contents by ID: each live batch's, and a copy left out's own when no batch holds the
/// same, given the highest ID + 1.
struct Contents {
    named: BTreeMap<u16, OrderContent>,
}

impl Contents {
    fn of(day: &Day) -> Self {
        let mut named = BTreeMap::new();
        for live in day.live.values() {
            for (content, &id) in live.saved.contents.iter().zip(&live.content_ids) {
                if !content.items.is_empty() {
                    named.insert(id, content.clone());
                }
            }
        }
        Contents { named }
    }

    fn id_of(&mut self, content: &OrderContent) -> Option<u16> {
        if content.items.is_empty() {
            return None;
        }
        if let Some((&id, _)) = self.named.iter().find(|(_, held)| *held == content) {
            return Some(id);
        }
        let id = self.named.keys().next_back().map_or(1, |id| id + 1);
        self.named.insert(id, content.clone());
        Some(id)
    }
}

/// The problems of the date's pages and batches, and for the summary the type of each page left
/// out and the types of each page's other problems.
#[derive(Default)]
struct Problems {
    pages: BTreeMap<(u8, u16), Vec<Problem>>,
    batch: Vec<(u16, Vec<Problem>)>,
    left_out: BTreeMap<(u8, u16), String>,
    kinds: BTreeMap<(u8, u16), Vec<String>>,
}

impl Problems {
    fn of_batch(&mut self, saved: &BatchSaved) {
        let mut on_batch = Vec::new();
        for left in &saved.left_out {
            let kind = match left.reason {
                LeftOutReason::Repeat { .. } => "repeat",
                LeftOutReason::RepeatNoneKept => "changed_copies",
                LeftOutReason::SavedEarlier { .. } => "saved_earlier",
            };
            self.page(left.pdf, left.page_start, Problem::of(kind));
            for page in left.page_start..=left.page_end {
                self.left_out
                    .insert((left.pdf.get(), page), kind.to_string());
            }
        }
        for run in &saved.left_out_pages {
            let kind = page_reason(run.reason);
            for page in run.page_start..=run.page_end {
                self.page(run.pdf, page, Problem::of(kind));
                self.left_out
                    .insert((run.pdf.get(), page), kind.to_string());
            }
        }
        for finding in saved.warnings.iter().chain(&saved.errors) {
            let problem = Problem {
                answer: finding.answer.clone(),
                ..Problem::of(finding.kind.as_str())
            };
            match (finding.pdf, finding.page, is_verifiers(finding)) {
                (Some(pdf), Some(page), false) => {
                    let at = (pdf.get(), page);
                    self.kinds.entry(at).or_default().push(problem.kind.clone());
                    self.page(pdf, page, problem);
                }
                _ => on_batch.push(Problem {
                    pdf_id: finding.pdf,
                    group_code: finding.group.clone(),
                    ..problem
                }),
            }
        }
        if !on_batch.is_empty() {
            self.batch.push((u16::from(saved.batch.get()), on_batch));
        }
    }

    fn page(&mut self, pdf: PdfId, page: u16, problem: Problem) {
        self.pages
            .entry((pdf.get(), page))
            .or_default()
            .push(problem);
    }

    fn root(self) -> problems_toml::Root {
        problems_toml::Root {
            schema: PROBLEMS_TOML_SCHEMA.to_string(),
            pages: (self.pages.into_iter())
                .map(|((pdf, page), problems)| PageProblems {
                    pdf_id: PdfId::new(pdf),
                    page,
                    problems,
                })
                .collect(),
            batch: Numbered(self.batch),
        }
    }
}

fn is_verifiers(finding: &SavedFinding) -> bool {
    VERIFIER_TYPES.contains(&finding.kind.as_str())
}

pub(super) fn page_reason(reason: PageReason) -> &'static str {
    reason.kind()
}
