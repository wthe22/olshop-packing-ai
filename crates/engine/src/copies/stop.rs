//! The pages a batch cannot place: every one of them is found before the batch stops, so the owner
//! sees them all at once, each input's pages of one fault together.

use std::fmt;

use crate::ids::OrderId;

/// What is wrong with a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageFault {
    /// A label part, but no Order ID by any of the three searches.
    NoOrderId,
    /// A page with no label part and no label before it in its input to continue.
    ContinuesNothing,
    /// A continuation page names another order than the copy it follows.
    ContinuesAnother { order_id: OrderId, copy_of: OrderId },
    /// A page that starts a copy and carries no packing slip.
    NoSlip,
    /// A page headed `Packing List`: the shop's list, not a shipping label.
    PackingList,
}

/// One input's pages (counted from 1) with the same fault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageProblem {
    /// The input, by its place in the batch's reading order.
    pub input: usize,
    pub name: String,
    pub fault: PageFault,
    pub pages: Vec<u16>,
}

/// Every page that cannot be placed, by input in reading order; the batch stops.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CopiesStop {
    pub problems: Vec<PageProblem>,
}

impl CopiesStop {
    /// The inputs the stop is about, by name, each once.
    pub fn inputs(&self) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::new();
        for problem in &self.problems {
            if !names.contains(&problem.name.as_str()) {
                names.push(&problem.name);
            }
        }
        names
    }

    pub(super) fn note(&mut self, input: usize, name: String, fault: PageFault, page: u16) {
        let same = self
            .problems
            .iter_mut()
            .find(|problem| problem.input == input && problem.fault == fault);
        match same {
            Some(problem) => problem.pages.push(page),
            None => self.problems.push(PageProblem {
                input,
                name,
                fault,
                pages: vec![page],
            }),
        }
    }

    pub(super) fn into_result<T>(mut self, read: T) -> Result<T, CopiesStop> {
        if self.problems.is_empty() {
            return Ok(read);
        }
        self.problems.sort_by_key(|problem| problem.input);
        Err(self)
    }
}

/// `1–3, 7`: the pages, a run of three or more written as its ends.
pub fn page_list(pages: &[u16]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut at = 0;
    while at < pages.len() {
        let mut end = at;
        while end + 1 < pages.len() && pages[end + 1] == pages[end] + 1 {
            end += 1;
        }
        match end - at {
            0 => parts.push(pages[at].to_string()),
            1 => parts.extend([pages[at].to_string(), pages[end].to_string()]),
            _ => parts.push(format!("{}–{}", pages[at], pages[end])),
        }
        at = end + 1;
    }
    parts.join(", ")
}

impl fmt::Display for PageFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PageFault::NoOrderId => f.write_str(
                "no Order ID. This does not look like a label download the app knows. Check the file.",
            ),
            PageFault::ContinuesNothing => f.write_str(
                "no label, and no label before it to continue. Download the labels again.",
            ),
            PageFault::ContinuesAnother { order_id, copy_of } => write!(
                f,
                "order {order_id}, but follows the label of order {copy_of}. Download the labels again."
            ),
            PageFault::NoSlip => f.write_str(
                "no packing slip. In the seller centre, download the labels again with Shipping \
                 label + Packing slip.",
            ),
            PageFault::PackingList => f.write_str(
                "a packing list, not a shipping label. Remove it from the file and read again.",
            ),
        }
    }
}

impl fmt::Display for CopiesStop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lines: Vec<String> = self
            .problems
            .iter()
            .map(|problem| {
                let word = if problem.pages.len() == 1 {
                    "page"
                } else {
                    "pages"
                };
                format!(
                    "{}, {word} {}: {}",
                    problem.name,
                    page_list(&problem.pages),
                    problem.fault
                )
            })
            .collect();
        f.write_str(&lines.join("\n"))
    }
}
