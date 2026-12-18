//! What the read that stood leaves to the next read of the batch: the values given and the copies
//! picked for the same files, the logos passed over, and its pages of the files read last, for the
//! early result.

use std::collections::BTreeMap;

use packing_batch::ChosenFile;
use packing_engine::copies::{Given, PageAt};
use packing_engine::orders::PageItem;
use packing_engine::repeats::Choices;

use crate::OpenDraft;

/// The files of the earlier read, by their place in its reading order, found among `files`.
fn place_in(open: &OpenDraft, files: &[ChosenFile], input: usize) -> Option<usize> {
    let sha256 = &open.draft.files.get(input)?.sha256;
    files.iter().position(|file| &file.sha256 == sha256)
}

/// The values given for the files still read, numbered as they now are; a file taken off takes its
/// values with it.
pub(super) fn given_for(open: &OpenDraft, files: &[ChosenFile]) -> Given {
    let moved = |at: &PageAt| {
        Some(PageAt {
            input: place_in(open, files, at.input)?,
            page: at.page,
        })
    };
    let given = &open.draft.given;
    Given {
        order_ids: remap(&given.order_ids, moved),
        tracking_ids: remap(&given.tracking_ids, moved),
        couriers: remap(&given.couriers, moved),
    }
}

fn remap<V: Clone>(
    values: &BTreeMap<PageAt, V>,
    moved: impl Fn(&PageAt) -> Option<PageAt>,
) -> BTreeMap<PageAt, V> {
    values
        .iter()
        .filter_map(|(at, value)| Some((moved(at)?, value.clone())))
        .collect()
}

/// The copies picked, while the files are the same ones in the same order: a pick names a copy by
/// its place in the reading order.
pub(super) fn choices_for(open: &OpenDraft, files: &[ChosenFile]) -> Choices {
    let same = open.draft.files.len() == files.len()
        && (open.draft.files.iter().zip(files)).all(|(was, now)| was.sha256 == now.sha256);
    if same {
        open.draft.choices.clone()
    } else {
        Choices::default()
    }
}

/// The earlier read's pages of the files at `rest`, numbered as they now are; none when one of them
/// was not read then.
pub(super) fn pages_of(
    open: &OpenDraft,
    files: &[ChosenFile],
    rest: &[usize],
) -> Option<Vec<PageItem>> {
    let mut pages = Vec::new();
    for &file in rest {
        let input = (open.draft.files.iter()).position(|was| was.sha256 == files[file].sha256)?;
        pages.extend(
            (open.draft.pages.iter())
                .filter(|(at, _, _)| *at == input)
                .map(|(_, page, text)| (file, *page, text.clone())),
        );
    }
    Some(pages)
}
