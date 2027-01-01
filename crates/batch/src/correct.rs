//! A saved batch corrected from its labels read again (Check data's **Fix**, and the migration's read
//! of a date of 3.x): each copy keeps its group, its pages and its place in the printing order, so
//! the group PDFs still match it, and takes the values its label gives today, by [`Merge`]. An
//! order whose courier logo or instant tag the rules do not know keeps its courier, and the logo or
//! tag is named for the owner to answer.

use std::collections::BTreeSet;
use std::path::PathBuf;

use packing_engine::ids::{BatchId, OrderId, PdfId};
use packing_engine::record::{
    Area, BatchSaved, CopyRead, FindingKind, LeftOutCopy, Named, OrderContent, OtherOrderIds,
    SavedFinding, SavedOrder, Sha256, Weight, finding_text,
};

use packing_engine::copies::Copy;
use packing_engine::label::guess_tracking_id;
use packing_engine::orders::{PageItem, UnseenLogo};

use crate::Draft;
use crate::pairing::Pairing;

/// A header image the rules do not know, met reading a batch again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unseen {
    pub batch: BatchId,
    /// The image, by the hash of its bytes.
    pub hash: String,
    /// The pages carrying it.
    pub pages: usize,
    pub order_ids: Vec<OrderId>,
    /// The stored label PDF and the 0-based page it is first on; none when no page was found.
    pub page: Option<(PathBuf, usize)>,
    /// The token of that page most like its tracking ID, for a new courier's form.
    pub tracking_id: Option<String>,
}

/// The header images of `draft` the rules do not know.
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
    unseen_in(batch, &read, &draft.unseen_logos)
}

/// The files, pages and copies of a read.
struct Read<'a> {
    paths: &'a [PathBuf],
    pages: &'a [PageItem],
    copies: &'a [Copy],
}

fn unseen_in(batch: BatchId, read: &Read<'_>, logos: &[UnseenLogo]) -> Vec<Unseen> {
    let path = |file: usize| read.paths.get(file).cloned();
    let logos = logos.iter().map(|logo| {
        let first = read
            .pages
            .iter()
            .find(|(_, _, text)| text.logos.iter().any(|seen| seen.hash == logo.hash));
        // The copy that page starts: its Order IDs are no tracking ID.
        let copy = first.and_then(|(file, page, _)| {
            (read.copies.iter())
                .find(|copy| copy.input == *file && usize::from(copy.page_start) == page + 1)
        });
        let order_ids = copy.map(Copy::order_ids).unwrap_or_default();
        Unseen {
            batch,
            hash: logo.hash.clone(),
            pages: logo.pages,
            order_ids: logo.order_ids.clone(),
            page: first.and_then(|(file, page, _)| Some((path(*file)?, *page))),
            tracking_id: first.and_then(|(_, _, text)| guess_tracking_id(text, &order_ids)),
        }
    });
    logos.collect()
}

/// How a read's values meet the saved ones: in a **Fix** each value found replaces the saved one;
/// in the migration a saved value stays and only one saved empty takes the one found. Either way a
/// value not found keeps the saved one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Merge {
    Fix,
    Fill,
}

/// What [`corrected`] keeps apart from the read.
pub(crate) struct Correction<'a> {
    pub merge: Merge,
    /// The orders whose courier logo or instant tag the rules do not know: they keep their courier.
    pub keep_courier: &'a BTreeSet<&'a OrderId>,
    /// The Order IDs the date's other batches hold: an order read as one of them stays as saved.
    pub taken: &'a BTreeSet<OrderId>,
}

/// `saved` with each copy's values as `fresh` (the same batch read again) gives them, by
/// [`Merge`]: a copy, printed or left out, read as the same copy (its first page and its number of
/// pages) takes them; one that reads otherwise, or whose new Order ID another order of the date
/// holds, stays as saved. A copy left out keeps its Order ID: the copy kept says why it was left
/// out. Its groups, pages, printing order, inputs, rule and outputs stay. The warnings on printed
/// pages become the read's ([`warnings`]); the others stay.
pub(crate) fn corrected(
    saved: &BatchSaved,
    fresh: &BatchSaved,
    how: &Correction<'_>,
) -> BatchSaved {
    let mut next = saved.clone();
    let mut contents: Vec<OrderContent> = Vec::new();
    let pairing = Pairing { saved, read: fresh };
    let mut held: BTreeSet<OrderId> = how.taken.clone();
    held.extend(saved.orders.iter().map(|order| order.order_id.clone()));
    for order in &mut next.orders {
        let before = values_of(order, &saved.contents);
        let again = pairing
            .of(order)
            .filter(|again| same_copy(saved, order, fresh, again));
        let found = match again {
            Some(again) if again.order_id != order.order_id && held.contains(&again.order_id) => {
                None
            }
            Some(again) => {
                if how.merge == Merge::Fix && again.order_id != order.order_id {
                    held.insert(again.order_id.clone());
                    order.order_id = again.order_id.clone();
                }
                let keep = how.keep_courier.contains(&again.order_id);
                Some(merged(
                    &before,
                    &values_of(again, &fresh.contents),
                    how.merge,
                    keep,
                ))
            }
            None => None,
        };
        let values = found.unwrap_or(before);
        let content = put(order, values);
        // The main Order ID read now may be one saved as another, or the other way round.
        let main = order.order_id.clone();
        order.other_ids.ids.retain(|id| *id != main);
        order.other_ids.pages.retain(|_, id| *id != main);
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
    for copy in &mut next.left_out {
        if let Some(found) = copy_read_on(fresh, saved, copy) {
            copy.read = merged(&copy.read, &found, how.merge, false);
        }
    }
    next.warnings = warnings(saved, fresh, &next);
    next
}

/// The SHA-256 of `batch`'s input `pdf`.
fn sha_of(batch: &BatchSaved, pdf: PdfId) -> Option<&Sha256> {
    let input = batch.inputs.iter().find(|input| input.pdf == pdf);
    input.map(|input| &input.sha256)
}

/// Whether `again` is the read of `order`'s copy: on the same input and first page, with as many
/// pages.
fn same_copy(
    saved: &BatchSaved,
    order: &SavedOrder,
    fresh: &BatchSaved,
    again: &SavedOrder,
) -> bool {
    sha_of(saved, order.pdf).is_some()
        && sha_of(saved, order.pdf) == sha_of(fresh, again.pdf)
        && order.page_start == again.page_start
        && order.page_end == again.page_end
}

/// The values the read gives the copy left out `copy`: its copy on the same pages, printed or left
/// out, with the same Order ID.
fn copy_read_on(fresh: &BatchSaved, saved: &BatchSaved, copy: &LeftOutCopy) -> Option<CopyRead> {
    let sha = sha_of(saved, copy.pdf)?;
    let on = |pdf: PdfId, start: u16, end: u16, id: &OrderId| {
        sha_of(fresh, pdf) == Some(sha)
            && (start, end) == (copy.page_start, copy.page_end)
            && *id == copy.order_id
    };
    let printed = (fresh.orders.iter())
        .find(|order| on(order.pdf, order.page_start, order.page_end, &order.order_id))
        .map(|order| values_of(order, &fresh.contents));
    printed.or_else(|| {
        (fresh.left_out.iter())
            .find(|left| on(left.pdf, left.page_start, left.page_end, &left.order_id))
            .map(|left| left.read.clone())
    })
}

/// A printed copy's values, its content out of `contents`.
fn values_of(order: &SavedOrder, contents: &[OrderContent]) -> CopyRead {
    CopyRead {
        other_ids: order.other_ids.clone(),
        tracking_id: order.tracking_id.clone(),
        courier: order.courier.clone(),
        shop: order.shop.clone(),
        content: (contents.get(usize::from(order.content)).cloned())
            .unwrap_or(OrderContent { items: Vec::new() }),
        total_quantity: order.total_quantity,
        ship_by_date: order.ship_by_date,
        area: order.area.clone(),
        weight: order.weight,
    }
}

/// `values` written into `order`; its content, to number.
fn put(order: &mut SavedOrder, values: CopyRead) -> OrderContent {
    order.other_ids = values.other_ids;
    order.tracking_id = values.tracking_id;
    order.courier = values.courier;
    order.shop = values.shop;
    order.total_quantity = values.total_quantity;
    order.ship_by_date = values.ship_by_date;
    order.area = values.area;
    order.weight = values.weight;
    values.content
}

fn pick<T>(merge: Merge, saved: Option<T>, found: Option<T>) -> Option<T> {
    match merge {
        Merge::Fix => found.or(saved),
        Merge::Fill => saved.or(found),
    }
}

/// `saved` and `found` met by `merge`; `keep_courier`: the saved courier stays.
fn merged(saved: &CopyRead, found: &CopyRead, merge: Merge, keep_courier: bool) -> CopyRead {
    let (saved, found) = (saved.clone(), found.clone());
    let grams = |weight: Weight| matches!(weight, Weight::Grams(_)).then_some(weight);
    let items = |content: OrderContent| (!content.items.is_empty()).then_some(content);
    let others = |found: OtherOrderIds| (!found.ids.is_empty()).then_some(found);
    CopyRead {
        other_ids: pick(merge, others(saved.other_ids), others(found.other_ids))
            .unwrap_or_default(),
        tracking_id: pick(merge, saved.tracking_id, found.tracking_id),
        courier: match keep_courier {
            true => saved.courier,
            false => pick(merge, saved.courier, found.courier),
        },
        shop: pick(merge, saved.shop, found.shop),
        content: pick(merge, items(saved.content), items(found.content))
            .unwrap_or(OrderContent { items: Vec::new() }),
        total_quantity: pick(merge, saved.total_quantity, found.total_quantity),
        ship_by_date: pick(merge, saved.ship_by_date, found.ship_by_date),
        area: Area {
            province: pick(merge, saved.area.province, found.area.province),
            city: pick(merge, saved.area.city, found.area.city),
            district: pick(merge, saved.area.district, found.area.district),
        },
        weight: pick(merge, grams(saved.weight), grams(found.weight)).unwrap_or(Weight::NotPrinted),
    }
}

/// The problems of a missing value: noted only where the cell is still empty.
const MISSING_VALUE: [&str; 2] = ["no_tracking_id", "no_order_id"];

/// `next`'s warnings: on each printed page, the read's, and why the read leaves that page out when
/// it reads otherwise now; a problem of a missing value only where the cell is still empty. The
/// warnings elsewhere (a copy left out, a page in no copy, none on a page) stay as saved.
fn warnings(saved: &BatchSaved, fresh: &BatchSaved, next: &BatchSaved) -> Vec<SavedFinding> {
    let order_on = |pdf: PdfId, page: u16| {
        (next.orders.iter())
            .find(|order| order.pdf == pdf && (order.page_start..=order.page_end).contains(&page))
    };
    let on_printed = |pdf: Option<PdfId>, page: Option<u16>| match (pdf, page) {
        (Some(pdf), Some(page)) => order_on(pdf, page).is_some(),
        _ => false,
    };
    // A page of the read, on the saved input with the same bytes.
    let saved_pdf = |pdf: PdfId| {
        let sha = sha_of(fresh, pdf)?;
        (saved.inputs.iter())
            .find(|input| &input.sha256 == sha)
            .map(|input| input.pdf)
    };
    let mut found: Vec<SavedFinding> = (saved.warnings.iter())
        .filter(|finding| !on_printed(finding.pdf, finding.page))
        .cloned()
        .collect();
    for finding in &fresh.warnings {
        let (Some(pdf), Some(page)) = (finding.pdf.and_then(saved_pdf), finding.page) else {
            continue;
        };
        let Some(order) = order_on(pdf, page) else {
            continue;
        };
        let filled = match finding.kind.as_str() {
            "no_tracking_id" => order.tracking_id.is_some(),
            kind => MISSING_VALUE.contains(&kind),
        };
        if !filled {
            found.push(SavedFinding {
                pdf: Some(pdf),
                ..finding.clone()
            });
        }
    }
    for run in &fresh.left_out_pages {
        let Some(pdf) = saved_pdf(run.pdf) else {
            continue;
        };
        for page in run.page_start..=run.page_end {
            let Some(order) = order_on(pdf, page) else {
                continue;
            };
            let kind = run.reason.kind();
            let named = Named {
                label: order
                    .tracking_id
                    .as_ref()
                    .map_or(order.order_id.as_str(), |id| id.as_str()),
                order_id: &order.order_id,
                page: Some(page),
                totals: None,
            };
            found.push(SavedFinding {
                kind: FindingKind::new(kind),
                pdf: Some(pdf),
                page: Some(page),
                order_id: Some(order.order_id.clone()),
                group: None,
                answer: None,
                text: finding_text(kind, &named),
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fix(saved: &BatchSaved, fresh: &BatchSaved, taken: &[&str]) -> BatchSaved {
        let taken: BTreeSet<OrderId> = taken.iter().map(|id| OrderId::new(*id)).collect();
        let keep = BTreeSet::new();
        let how = Correction {
            merge: Merge::Fix,
            keep_courier: &keep,
            taken: &taken,
        };
        corrected(saved, fresh, &how)
    }

    #[test]
    fn an_order_keeps_its_group_and_place_and_takes_its_labels_fields() {
        let saved = testkit::batch(1, Vec::new());
        // Read again: the variant without its stray space, the first order now in group Z, the
        // second's courier unknown, the rows in another order.
        let mut fresh = saved.clone();
        fresh.contents[0].items[0].variant = "hon da".into();
        fresh.orders.reverse();
        fresh.orders[2].group = "Z".into();
        fresh.orders[1].courier = Some(packing_engine::ids::CourierCode::new("spx"));
        fresh.orders[0].shop = Some("Toko Lain".into());
        let second = OrderId::new("580000000000000003");
        let keep = BTreeSet::from([&second]);
        let how = Correction {
            merge: Merge::Fix,
            keep_courier: &keep,
            taken: &BTreeSet::new(),
        };
        let next = corrected(&saved, &fresh, &how);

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
    fn the_other_order_ids_found_are_written_and_never_the_main_one() {
        let id = |last: u8| OrderId::new(format!("58000000000000000{last}"));
        let others = |ids: &[u8]| OtherOrderIds {
            ids: ids.iter().map(|&last| id(last)).collect(),
            pages: Default::default(),
        };
        let mut saved = testkit::batch(1, Vec::new());
        let mut fresh = saved.clone();
        fresh.orders[0].other_ids = others(&[7]);
        saved.orders[1].other_ids = others(&[8]);
        // The saved main one is read as another now, and another as the main one.
        saved.orders[2].other_ids = others(&[9]);
        (fresh.orders[2].order_id, fresh.orders[2].other_ids) = (id(9), others(&[2]));
        let next = fix(&saved, &fresh, &[]);
        let found: Vec<_> = (next.orders.iter())
            .map(|order| (order.order_id.clone(), order.other_ids.clone()))
            .collect();
        let want = [
            (id(1), others(&[7])),
            (id(3), others(&[8])),
            (id(9), others(&[2])),
        ];
        assert_eq!(found, want, "one not found stays as saved");
    }

    #[test]
    fn a_value_not_found_stays_and_an_order_id_found_is_written_unless_another_order_holds_it() {
        let saved = testkit::batch(1, Vec::new());
        let mut fresh = saved.clone();
        fresh.orders[0].tracking_id = None;
        fresh.orders[0].order_id = OrderId::new("580000000000000091");
        fresh.orders[1].order_id = OrderId::new("580000000000000002");
        fresh.orders[2].area.city = Some("Kota Baru".into());
        fresh.warnings.push(SavedFinding {
            kind: FindingKind::new("no_tracking_id"),
            pdf: Some(PdfId::new(1)),
            page: Some(1),
            order_id: Some(OrderId::new("580000000000000091")),
            group: None,
            answer: None,
            text: String::new(),
        });
        let next = fix(&saved, &fresh, &[]);
        assert_eq!(next.orders[0].order_id.as_str(), "580000000000000091");
        assert_eq!(
            next.orders[0].tracking_id, saved.orders[0].tracking_id,
            "a tracking ID not found keeps the saved one"
        );
        assert_eq!(
            next.orders[1].order_id, saved.orders[1].order_id,
            "580000000000000002 is held by the order on page 2: the row stays as saved"
        );
        assert_eq!(next.orders[2].area.city.as_deref(), Some("Kota Baru"));
        let kinds: Vec<&str> = next.warnings.iter().map(|w| w.kind.as_str()).collect();
        assert!(
            !kinds.contains(&"no_tracking_id"),
            "the cell is not empty: {kinds:?}"
        );

        let held = fix(&saved, &fresh, &["580000000000000091"]);
        assert_eq!(
            held.orders[0], saved.orders[0],
            "another batch of the date holds the new Order ID"
        );
    }

    #[test]
    fn a_printed_page_that_reads_otherwise_stays_as_saved_with_why() {
        let saved = testkit::batch(1, Vec::new());
        let mut fresh = saved.clone();
        let gone = fresh.orders.remove(2);
        fresh
            .left_out_pages
            .push(packing_engine::record::LeftOutPages {
                pdf: gone.pdf,
                page_start: gone.page_start,
                page_end: gone.page_end,
                reason: packing_engine::record::PageReason::NotALabel,
            });
        fresh.warnings.clear();
        let next = fix(&saved, &fresh, &[]);
        assert_eq!(next.orders, saved.orders, "word for word");
        let on_page_2: Vec<&str> = (next.warnings.iter())
            .filter(|w| w.page == Some(2))
            .map(|w| w.kind.as_str())
            .collect();
        assert_eq!(
            on_page_2,
            ["not_a_label"],
            "the saved warning there is the read's now"
        );
    }

    #[test]
    fn the_migrations_read_fills_only_what_was_saved_empty_and_a_copy_left_out_too() {
        let mut saved = testkit::batch(1, Vec::new());
        saved.orders[0].area.city = None;
        let mut fresh = saved.clone();
        fresh.orders[0].area.city = Some("Kota Contoh".into());
        fresh.orders[0].shop = Some("Toko Lain".into());
        fresh.left_out[0].read.tracking_id = saved.orders[0].tracking_id.clone();
        let how = Correction {
            merge: Merge::Fill,
            keep_courier: &BTreeSet::new(),
            taken: &BTreeSet::new(),
        };
        let next = corrected(&saved, &fresh, &how);
        assert_eq!(next.orders[0].area.city.as_deref(), Some("Kota Contoh"));
        assert_eq!(
            next.orders[0].shop, saved.orders[0].shop,
            "a saved value stays"
        );
        assert_eq!(
            next.left_out[0].read.tracking_id, saved.orders[0].tracking_id,
            "the copy left out takes its values"
        );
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
        let found = unseen_in(BatchId::FIRST, &read, &logos);
        let at: Vec<_> = found
            .iter()
            .map(|u| (u.hash.clone(), u.page.clone()))
            .collect();
        assert_eq!(at, [("bbbb".to_string(), Some((paths[0].clone(), 1)))]);
    }
}
