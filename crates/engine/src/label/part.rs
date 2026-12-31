//! The label part of a page (labels/reading.md, *The label part*): all it prints but the seller's
//! and the buyer's own words — the slip's product rows and the buyer's message — which may hold any
//! word: a courier's keyword, a caption, a number an ID's form fits (a product named "Packing
//! List", a SKU `GKS-01`). Every label field is read from this part only. A reader takes a page and
//! works the part out, or the part already worked out ([`Labelled`]), so no caller can read past it.

use std::borrow::Cow;

use crate::slip::free_words;
use crate::text::{PageText, spaceless};

/// What a reader reads the label part of: a page, or its label part, which a page read for many
/// fields works out once.
pub trait Labelled {
    fn label(&self) -> Cow<'_, LabelPart>;
}

impl Labelled for PageText {
    fn label(&self) -> Cow<'_, LabelPart> {
        Cow::Owned(LabelPart::of(self))
    }
}

impl Labelled for LabelPart {
    fn label(&self) -> Cow<'_, LabelPart> {
        Cow::Borrowed(self)
    }
}

/// The label part of one page.
#[derive(Clone)]
pub struct LabelPart {
    /// The page with only the label part's runs. Its `text` is still the whole page's: the reading
    /// order PDFium gives does not follow the rows, so a value read from it counts only where
    /// [`LabelPart::prints`] finds it.
    pub page: PageText,
    /// The label part's runs one after another, whitespace left out; `None` on a page with no
    /// slip, all of whose text is label.
    squashed: Option<String>,
}

impl LabelPart {
    pub fn of(page: &PageText) -> Self {
        let Some(free) = free_words(page) else {
            return Self {
                page: page.clone(),
                squashed: None,
            };
        };
        let runs: Vec<_> = (page.runs.iter().zip(free))
            .filter(|(_, free)| !free)
            .map(|(run, _)| run.clone())
            .collect();
        let squashed = runs.iter().map(|run| spaceless(&run.text)).collect();
        Self {
            page: PageText {
                text: page.text.clone(),
                runs,
                width: page.width,
                height: page.height,
                logos: page.logos.clone(),
            },
            squashed: Some(squashed),
        }
    }

    /// Whether the label part prints `value`, whatever the spacing: a spaced-out page prints one
    /// letter a run.
    pub fn prints(&self, value: &str) -> bool {
        self.squashed
            .as_ref()
            .is_none_or(|label| label.contains(&*spaceless(value)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::Run;

    fn run(y: f64, x: f64, text: &str) -> Run {
        Run {
            x,
            y,
            right: x + 5.0 * text.len() as f64,
            text: text.into(),
        }
    }

    fn page(runs: Vec<Run>) -> PageText {
        let text = runs
            .iter()
            .map(|r| r.text.clone())
            .collect::<Vec<_>>()
            .join("\n");
        PageText {
            text,
            runs,
            width: 300.0,
            height: 400.0,
            logos: Vec::new(),
        }
    }

    #[test]
    fn the_product_rows_and_the_buyers_message_are_not_label() {
        let page = page(vec![
            run(380.0, 10.0, "JY0000001234"),
            run(300.0, 10.0, "Product Name"),
            run(300.0, 120.0, "SKU"),
            run(300.0, 160.0, "Seller SKU"),
            run(300.0, 240.0, "Qty"),
            run(280.0, 10.0, "Stiker GKS-01 JX0000009999"),
            run(280.0, 240.0, "1"),
            run(260.0, 200.0, "Qty Total:"),
            run(260.0, 260.0, "1"),
            run(240.0, 10.0, "Order ID:"),
            run(240.0, 60.0, "580000000000000001"),
            run(220.0, 10.0, "Customer Message"),
            run(220.0, 100.0, "Packing List"),
        ]);
        let label = LabelPart::of(&page);
        assert_eq!(label.page.text, page.text);
        assert!(label.prints("JY 0000001234"));
        assert!(label.prints("Product Name"));
        assert!(label.prints("580000000000000001"), "the slip's own footer");
        assert!(!label.prints("JX0000009999"), "a product row");
        assert!(!label.prints("Packing List"), "the buyer's message");
    }

    #[test]
    fn a_table_the_page_cuts_runs_to_its_foot_but_for_the_slips_own_lines() {
        let page = page(vec![
            run(300.0, 10.0, "Product Name"),
            run(300.0, 120.0, "SKU"),
            run(300.0, 160.0, "Seller SKU"),
            run(300.0, 240.0, "Qty"),
            run(280.0, 10.0, "Kertas Packing List"),
            run(280.0, 240.0, "1"),
            run(40.0, 10.0, "Order ID: 580000000000000002"),
        ]);
        let label = LabelPart::of(&page);
        assert!(label.prints("580000000000000002"));
        assert!(!label.prints("Kertas"));
    }

    #[test]
    fn a_page_with_no_slip_is_label_all_through() {
        let page = page(vec![run(380.0, 10.0, "Penerima"), run(100.0, 10.0, "GKS")]);
        let label = LabelPart::of(&page);
        assert_eq!(label.page, page);
        assert!(label.prints("anything at all"));
    }
}
