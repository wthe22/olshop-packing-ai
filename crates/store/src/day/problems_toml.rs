//! `problems.toml`: everything to take note of, by page: problems, warnings, why a page was left
//! out, and the verifier's findings on a batch saved anyway. Each is stored as its parts: its type,
//! the owner's answer, and the input or group PDF a batch's finding is about.

use packing_engine::ids::PdfId;
use packing_engine::schema::Schema;
use serde::{Deserialize, Serialize};

use super::numbered::Numbered;

pub const PROBLEMS_TOML_SCHEMA: Schema = Schema::new(1, 0);

/// Every type a problem may have: the read's problems and warnings, why a page was left out, and
/// the verifier's.
pub const PROBLEM_TYPES: [&str; 23] = [
    "unknown_logo",
    "no_order_id",
    "unknown_courier",
    "courier_conflict",
    "no_tracking_id",
    "changed_copies",
    "saved_earlier",
    "repeat",
    "packing_list",
    "not_a_label",
    "other_order",
    "unknown_page",
    "no_packing_slip",
    "slip_next_page",
    "no_area",
    "no_ship_by",
    "qty_total_differs",
    "missing",
    "doubled",
    "order_id_twice",
    "no_input",
    "split_over_files",
    "other_order_of_pages",
];

/// The verifier's types: on a batch saved anyway.
pub const VERIFIER_TYPES: [&str; 6] = [
    "missing",
    "doubled",
    "order_id_twice",
    "no_input",
    "split_over_files",
    "other_order_of_pages",
];

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Root {
    pub schema: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<PageProblems>,
    #[serde(default, skip_serializing_if = "Numbered::is_empty")]
    pub batch: Numbered<Vec<Problem>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct PageProblems {
    pub pdf_id: PdfId,
    pub page: u16,
    pub problems: Vec<Problem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Problem {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_id: Option<PdfId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_code: Option<String>,
}

impl Problem {
    pub fn of(kind: &str) -> Self {
        Problem {
            kind: kind.to_string(),
            answer: None,
            pdf_id: None,
            group_code: None,
        }
    }
}

pub(super) fn text_of(root: &Root) -> String {
    toml::to_string(root).expect("plain TOML")
}

/// The file read, each type one this copy knows; the error says what is wrong.
pub(super) fn read(text: &str) -> Result<Root, toml::de::Error> {
    toml::from_str(text)
}

/// The first type `root` holds that is not one this copy knows.
pub(super) fn unknown_type(root: &Root) -> Option<&str> {
    let pages = root.pages.iter().flat_map(|page| &page.problems);
    let batches = root.batch.0.iter().flat_map(|(_, problems)| problems);
    pages
        .chain(batches)
        .map(|problem| problem.kind.as_str())
        .find(|kind| !PROBLEM_TYPES.contains(kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn problems_read_back_as_written() {
        let root = Root {
            schema: PROBLEMS_TOML_SCHEMA.to_string(),
            pages: vec![PageProblems {
                pdf_id: PdfId::new(2),
                page: 1,
                problems: vec![
                    Problem::of("slip_next_page"),
                    Problem {
                        answer: Some("JY0000005678".into()),
                        ..Problem::of("no_tracking_id")
                    },
                ],
            }],
            batch: Numbered(vec![(
                3,
                vec![Problem {
                    group_code: Some("A".into()),
                    ..Problem::of("missing")
                }],
            )]),
        };
        let text = text_of(&root);
        assert!(text.contains("type = \"no_tracking_id\""), "{text}");
        let read = read(&text).unwrap();
        assert_eq!(read.pages, root.pages);
        assert_eq!(read.batch, root.batch);
        assert_eq!(unknown_type(&read), None);
    }
}
