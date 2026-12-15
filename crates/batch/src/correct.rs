//! A saved batch corrected from its labels read again (Check data's **Fix**): each order keeps its
//! group, its pages and its place in the printing order, so the group PDFs still match it, and takes
//! every field its label gives today. An order whose courier logo or instant tag the rules do not
//! know keeps its courier, and the logo or tag is named for the owner to answer.

use std::collections::BTreeSet;
use std::path::PathBuf;

use packing_engine::ids::{BatchId, OrderId};
use packing_engine::record::{BatchSaved, OrderContent};

use packing_engine::copies::Copy;
use packing_engine::label::guess_tracking_id;
use packing_engine::orders::{PageItem, UnseenLogo, UnseenTag};

use crate::Draft;

/// A courier logo or an instant tag the rules do not know, met reading a batch again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unseen {
    pub batch: BatchId,
    pub what: UnseenWhat,
    /// The pages carrying it.
    pub pages: usize,
    pub order_ids: Vec<OrderId>,
    /// The stored label PDF and the 0-based page it is first on; none when no page was found.
    pub page: Option<(PathBuf, usize)>,
    /// A logo's: the token of that page most like its tracking ID, for a new courier's form.
    pub tracking_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnseenWhat {
    /// A header image, by the hash of its bytes.
    Logo(String),
    /// An instant label's service tag.
    Tag(String),
}

/// The logos and tags of `draft` the rules do not know.
pub(crate) fn unseen(batch: BatchId, draft: &Draft) -> Vec<Unseen> {
    let paths: Vec<PathBuf> = draft
        .files
        .iter()
        .map(|chosen| chosen.path.clone())
        .collect();
    let read = Read {
        paths: &paths,
        pages: &draft.pages,
        copies: &draft.copies,
    };
    unseen_in(batch, &read, &draft.unseen_logos, &draft.unseen_tags)
}

/// The files, pages and copies of a read.
struct Read<'a> {
    paths: &'a [PathBuf],
    pages: &'a [PageItem],
    copies: &'a [Copy],
}

fn unseen_in(
    batch: BatchId,
    read: &Read<'_>,
    logos: &[UnseenLogo],
    tags: &[UnseenTag],
) -> Vec<Unseen> {
    let path = |file: usize| read.paths.get(file).cloned();
    let logos = logos.iter().map(|logo| {
        let first = read
            .pages
            .iter()
            .find(|(_, _, text)| text.logos.iter().any(|seen| seen.hash == logo.hash));
        Unseen {
            batch,
            what: UnseenWhat::Logo(logo.hash.clone()),
            pages: logo.pages,
            order_ids: logo.order_ids.clone(),
            page: first.and_then(|(file, page, _)| Some((path(*file)?, *page))),
            tracking_id: first.and_then(|(_, _, text)| guess_tracking_id(&text.text)),
        }
    });
    let tags = tags.iter().map(|tag| {
        let page = read
            .copies
            .iter()
            .find(|copy| tag.order_ids.contains(&copy.order_id))
            // Counted from 1 on a copy, from 0 on a page.
            .and_then(|copy| {
                Some((
                    path(copy.input)?,
                    usize::from(copy.page_start.saturating_sub(1)),
                ))
            });
        Unseen {
            batch,
            what: UnseenWhat::Tag(tag.tag.clone()),
            pages: tag.pages,
            order_ids: tag.order_ids.clone(),
            page,
            tracking_id: None,
        }
    });
    logos.chain(tags).collect()
}

/// `saved` with each order's fields as `fresh` (the same batch read again) gives them; its groups,
/// pages, printing order, inputs, rule, outputs and left-out copies stay. An order in `keep_courier`
/// keeps its courier; an order `fresh` does not give stays as saved.
pub(crate) fn corrected(
    saved: &BatchSaved,
    fresh: &BatchSaved,
    keep_courier: &BTreeSet<&OrderId>,
) -> BatchSaved {
    let mut next = saved.clone();
    let mut contents: Vec<OrderContent> = Vec::new();
    for order in &mut next.orders {
        let content = match fresh.orders.iter().find(|o| o.order_id == order.order_id) {
            Some(again) => {
                order.tracking_id = again.tracking_id.clone();
                if !keep_courier.contains(&order.order_id) {
                    order.courier = again.courier.clone();
                }
                order.shop = again.shop.clone();
                order.total_quantity = again.total_quantity;
                order.ship_by_date = again.ship_by_date;
                order.area = again.area.clone();
                order.weight = again.weight;
                fresh.contents[usize::from(again.content)].clone()
            }
            None => saved.contents[usize::from(order.content)].clone(),
        };
        let at = contents
            .iter()
            .position(|seen| *seen == content)
            .unwrap_or_else(|| {
                contents.push(content);
                contents.len() - 1
            });
        order.content = u16::try_from(at).expect("a batch holds under 65536 contents");
    }
    next.contents = contents;
    next.warnings = fresh.warnings.clone();
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_order_keeps_its_group_and_place_and_takes_its_labels_fields() {
        let saved = testkit::batch(1, Vec::new());
        // Read again: the variant without its stray space, the first order now in group Z, the
        // second's courier unknown, the rows in another order.
        let mut fresh = saved.clone();
        fresh.contents[0].items[0].variant = "hon da".into();
        fresh.orders.reverse();
        fresh.orders[2].group = "Z".into();
        fresh.orders[1].courier = None;
        fresh.orders[0].shop = Some("Toko Lain".into());
        let second = OrderId::new("580000000000000003");
        let next = corrected(&saved, &fresh, &BTreeSet::from([&second]));

        let codes: Vec<&str> = next.orders.iter().map(|o| o.group.as_str()).collect();
        assert_eq!(codes, ["A", "A", "Z"], "each order where it was printed");
        let ids: Vec<&str> = next.orders.iter().map(|o| o.order_id.as_str()).collect();
        let saved_ids: Vec<&str> = saved.orders.iter().map(|o| o.order_id.as_str()).collect();
        assert_eq!(ids, saved_ids, "in its printing order");
        assert_eq!(
            next.contents[usize::from(next.orders[0].content)].items[0].variant,
            "hon da"
        );
        assert_eq!(
            next.orders[1].courier, saved.orders[1].courier,
            "an unknown logo keeps the courier"
        );
        assert_eq!(next.orders[2].shop.as_deref(), Some("Toko Lain"));
        assert_eq!(
            next.contents.len(),
            2,
            "the contents numbered again, each once"
        );
        assert_eq!(next.outputs, saved.outputs);
    }

    #[test]
    fn an_unknown_logo_and_tag_name_the_page_each_is_first_on() {
        use packing_engine::text::{LogoImage, PageText};
        let paths = [PathBuf::from("labels-1.pdf")];
        let page = |hash: &str| PageText {
            logos: vec![LogoImage {
                hash: hash.into(),
                appearance: None,
            }],
            ..PageText::default()
        };
        let pages = [(0, 0, page("aaaa")), (0, 1, page("bbbb"))];
        let copies = [testkit::copy("580000000000000002", 0, 2, Vec::new())];
        let read = Read {
            paths: &paths,
            pages: &pages,
            copies: &copies,
        };
        let ids = vec![OrderId::new("580000000000000002")];
        let logos = [UnseenLogo {
            hash: "bbbb".into(),
            appearance: None,
            pages: 1,
            order_ids: ids.clone(),
        }];
        let tags = [UnseenTag {
            tag: "GRB".into(),
            pages: 1,
            order_ids: ids,
        }];
        let found = unseen_in(BatchId::FIRST, &read, &logos, &tags);
        let at: Vec<_> = found
            .iter()
            .map(|u| (u.what.clone(), u.page.clone()))
            .collect();
        let second = Some((paths[0].clone(), 1));
        assert_eq!(
            at,
            [
                (UnseenWhat::Logo("bbbb".into()), second.clone()),
                (UnseenWhat::Tag("GRB".into()), second),
            ]
        );
    }
}
