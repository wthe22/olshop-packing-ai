//! Each saved order paired with its label read again by the page it starts on: the input PDF, by
//! its bytes, and the page. An Order ID an older build read wrong is paired with its label all the
//! same, and **Fix** writes the label's. The pages that read otherwise now are named for Check
//! data and stay as saved: a page that starts no saved order but reads as one, and a saved order
//! whose label reads as no order of its own.

use packing_engine::ids::{BatchId, OrderId, PdfId};
use packing_engine::record::{BatchSaved, PageReason, SavedOrder, Sha256};

/// A page of a batch that reads otherwise than it was saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageRead {
    pub batch: BatchId,
    /// The input PDF's name when it was chosen.
    pub file: String,
    pub page: u16,
    pub now: PageNow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageNow {
    /// The page starts no saved order and reads as this one now; `printed_with`: the saved
    /// order whose pages hold it, none when it is in no group PDF.
    Order {
        order_id: OrderId,
        printed_with: Option<OrderId>,
    },
    /// The saved order that starts on the page; its label reads as no order of its own now.
    NoOrder { order_id: OrderId, reads: Reads },
}

/// What a saved order's page reads as now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reads {
    /// A page in no copy, and why.
    LeftOut(PageReason),
    /// A later page of this order.
    PartOf(OrderId),
    /// A copy of this order that is left out.
    CopyOf(OrderId),
    /// Nothing the read names.
    Nothing,
}

/// A saved batch and the same batch as its labels read again.
pub(crate) struct Pairing<'a> {
    pub saved: &'a BatchSaved,
    pub read: &'a BatchSaved,
}

/// A page: its input PDF's bytes, the same whatever number the input has, and its number.
struct PageOf<'a> {
    sha: Option<&'a Sha256>,
    page: u16,
}

/// A run of pages of one input PDF.
struct Pages<'a> {
    sha: Option<&'a Sha256>,
    start: u16,
    end: u16,
}

impl Pages<'_> {
    fn starts_on(&self, at: &PageOf<'_>) -> bool {
        self.sha.is_some() && self.sha == at.sha && self.start == at.page
    }

    fn holds(&self, at: &PageOf<'_>) -> bool {
        self.sha.is_some() && self.sha == at.sha && (self.start..=self.end).contains(&at.page)
    }
}

fn sha(batch: &BatchSaved, pdf: PdfId) -> Option<&Sha256> {
    let input = batch.inputs.iter().find(|input| input.pdf == pdf);
    input.map(|input| &input.sha256)
}

fn pages_of<'a>(batch: &'a BatchSaved, order: &SavedOrder) -> Pages<'a> {
    Pages {
        sha: sha(batch, order.pdf),
        start: order.page_start,
        end: order.page_end,
    }
}

fn first_page<'a>(batch: &'a BatchSaved, order: &SavedOrder) -> PageOf<'a> {
    PageOf {
        sha: sha(batch, order.pdf),
        page: order.page_start,
    }
}

impl<'a> Pairing<'a> {
    /// The order read that starts on the page `order` starts on; else the one with its Order ID.
    pub fn of(&self, order: &SavedOrder) -> Option<&'a SavedOrder> {
        let page = first_page(self.saved, order);
        let read = &self.read.orders;
        let on_page = (read.iter()).find(|again| pages_of(self.read, again).starts_on(&page));
        on_page.or_else(|| read.iter().find(|again| again.order_id == order.order_id))
    }

    /// The pages that read otherwise now, in the read's order then the saved order's.
    pub fn pages(&self, batch: BatchId) -> Vec<PageRead> {
        let file = |pdf| {
            let input = self.saved.inputs.iter().find(|input| input.pdf == pdf);
            input
                .map(|input| input.filename.clone())
                .unwrap_or_default()
        };
        let file_read = |pdf| {
            let input = self.read.inputs.iter().find(|input| input.pdf == pdf);
            input
                .map(|input| input.filename.clone())
                .unwrap_or_default()
        };
        let paired: Vec<&OrderId> = (self.saved.orders.iter())
            .filter_map(|order| self.of(order))
            .map(|again| &again.order_id)
            .collect();
        let mut found = Vec::new();
        for again in &self.read.orders {
            if paired.contains(&&again.order_id) {
                continue;
            }
            let page = first_page(self.read, again);
            let with =
                (self.saved.orders.iter()).find(|order| pages_of(self.saved, order).holds(&page));
            found.push(PageRead {
                batch,
                file: file_read(again.pdf),
                page: again.page_start,
                now: PageNow::Order {
                    order_id: again.order_id.clone(),
                    printed_with: with.map(|order| order.order_id.clone()),
                },
            });
        }
        for order in &self.saved.orders {
            if self.of(order).is_none() {
                found.push(PageRead {
                    batch,
                    file: file(order.pdf),
                    page: order.page_start,
                    now: PageNow::NoOrder {
                        order_id: order.order_id.clone(),
                        reads: self.reads(&first_page(self.saved, order)),
                    },
                });
            }
        }
        found
    }

    /// What the read makes of a page that starts no order in it.
    fn reads(&self, page: &PageOf<'_>) -> Reads {
        let read = self.read;
        let at = |pdf, start, end| Pages {
            sha: sha(read, pdf),
            start,
            end,
        };
        if let Some(left) = (read.left_out_pages.iter())
            .find(|left| at(left.pdf, left.page_start, left.page_end).holds(page))
        {
            return Reads::LeftOut(left.reason);
        }
        if let Some(order) = (read.orders.iter()).find(|order| pages_of(read, order).holds(page)) {
            return Reads::PartOf(order.order_id.clone());
        }
        match (read.left_out.iter())
            .find(|copy| at(copy.pdf, copy.page_start, copy.page_end).holds(page))
        {
            Some(copy) => Reads::CopyOf(copy.order_id.clone()),
            None => Reads::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use packing_engine::record::LeftOutPages;

    use super::*;

    #[test]
    fn an_order_pairs_by_its_page_even_when_its_order_id_was_read_wrong() {
        let saved = testkit::batch(1, Vec::new());
        let mut read = saved.clone();
        read.orders[0].order_id = OrderId::new("580000000000000091");
        // The same bytes under another number, as a later batch of the date can make them.
        for input in &mut read.inputs {
            input.pdf = PdfId::new(7);
        }
        for order in &mut read.orders {
            order.pdf = PdfId::new(7);
        }
        let pairing = Pairing {
            saved: &saved,
            read: &read,
        };
        let paired = pairing.of(&saved.orders[0]).unwrap();
        assert_eq!(paired.order_id.as_str(), "580000000000000091");
        assert!(pairing.pages(BatchId::FIRST).is_empty());
    }

    #[test]
    fn a_page_that_reads_otherwise_is_named_with_what_it_reads_as() {
        let saved = testkit::batch(1, Vec::new());
        let mut read = saved.clone();
        // The second order's page is a packing list now; a page left out before reads as an order.
        let gone = read.orders.remove(1);
        read.left_out_pages.push(LeftOutPages {
            pdf: gone.pdf,
            page_start: gone.page_start,
            page_end: gone.page_end,
            reason: PageReason::PackingList,
        });
        let mut new = read.orders[0].clone();
        (new.order_id, new.page_start, new.page_end) = (OrderId::new("580000000000000005"), 9, 9);
        read.orders.push(new);
        let pairing = Pairing {
            saved: &saved,
            read: &read,
        };
        let pages = pairing.pages(BatchId::FIRST);
        let now: Vec<(u16, &PageNow)> = pages.iter().map(|page| (page.page, &page.now)).collect();
        assert_eq!(
            now,
            [
                (
                    9,
                    &PageNow::Order {
                        order_id: OrderId::new("580000000000000005"),
                        printed_with: None,
                    }
                ),
                (
                    3,
                    &PageNow::NoOrder {
                        order_id: OrderId::new("580000000000000003"),
                        reads: Reads::LeftOut(PageReason::PackingList),
                    }
                ),
            ]
        );
        assert_eq!(pages[0].file, "labels_1.pdf");
    }

    #[test]
    fn a_saved_page_read_as_part_or_copy_of_another_order_says_which() {
        let saved = testkit::batch(1, Vec::new());
        let mut read = saved.clone();
        // The order on page 3 is read as the second page of the order on page 2.
        let gone = read.orders.remove(1);
        read.orders[1].page_end = gone.page_start;
        let pairing = Pairing {
            saved: &saved,
            read: &read,
        };
        let reads =
            |pages: Vec<PageRead>| pages.into_iter().map(|page| page.now).collect::<Vec<_>>();
        assert_eq!(
            reads(pairing.pages(BatchId::FIRST)),
            [PageNow::NoOrder {
                order_id: OrderId::new("580000000000000003"),
                reads: Reads::PartOf(OrderId::new("580000000000000002")),
            }]
        );

        // Page 4, a copy left out, starts a saved order that is read as none of its own.
        let mut saved = saved.clone();
        let mut fourth = saved.orders[0].clone();
        (fourth.order_id, fourth.page_start, fourth.page_end) =
            (OrderId::new("580000000000000004"), 4, 4);
        saved.orders.push(fourth);
        let pairing = Pairing {
            saved: &saved,
            read: &saved.clone(),
        };
        assert!(
            pairing.pages(BatchId::FIRST).is_empty(),
            "each order paired"
        );
        let mut read = saved.clone();
        read.orders.pop();
        let pairing = Pairing {
            saved: &saved,
            read: &read,
        };
        assert_eq!(
            reads(pairing.pages(BatchId::FIRST)),
            [PageNow::NoOrder {
                order_id: OrderId::new("580000000000000004"),
                reads: Reads::CopyOf(OrderId::new("580000000000000001")),
            }]
        );
        read.left_out.clear();
        let pairing = Pairing {
            saved: &saved,
            read: &read,
        };
        assert_eq!(
            reads(pairing.pages(BatchId::FIRST)),
            [PageNow::NoOrder {
                order_id: OrderId::new("580000000000000004"),
                reads: Reads::Nothing,
            }]
        );
    }
}
