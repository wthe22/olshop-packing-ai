//! The logo prompt (new-batch.md): the header images the rules do not know, each with the logo as
//! printed and the label page it is on, then the instant tags no courier holds with their page, and
//! the owner's answer written into
//! `parser.toml`, after which the draft's copies are read again with the rules it now holds.

use std::collections::HashMap;
use std::path::PathBuf;

use packing_batch::Draft;
use packing_engine::ids::CourierCode;
use packing_engine::label::guess_tracking_id;
use packing_engine::orders::LogoAnswer;
use packing_engine::workflows::{LogoIs, Workflows, remember_logo, remember_tag};
use packing_pdf::read;
use packing_pdf::worker::PdfWorker;

use crate::settings;
use crate::{AppState, OpenDraft, Pictures};

use super::read::read_result;
use super::views::{LogoView, ReadResult, TagView};

/// The unseen logos the owner has not passed over, in first-seen order.
pub(super) fn logo_views(open: &OpenDraft) -> Vec<LogoView> {
    open.draft
        .unseen_logos
        .iter()
        .filter(|logo| !open.skipped_logos.contains(&logo.hash))
        .map(|logo| LogoView {
            hash: logo.hash.clone(),
            pages: logo.pages,
            orders: logo.orders(),
            picture: open
                .pictures
                .get(&logo.hash)
                .and_then(|seen| seen.logo.clone()),
            page: open
                .pictures
                .get(&logo.hash)
                .and_then(|seen| seen.page.clone()),
            tracking_id: open
                .draft
                .pages
                .iter()
                .find(|(_, _, text)| text.logos.iter().any(|seen| seen.hash == logo.hash))
                .and_then(|(_, _, text)| guess_tracking_id(&text.text)),
        })
        .collect()
}

/// The unseen instant tags the owner has not passed over, in first-seen order.
pub(super) fn tag_views(open: &OpenDraft) -> Vec<TagView> {
    open.draft
        .unseen_tags
        .iter()
        .filter(|tag| !open.skipped_tags.contains(&tag.tag))
        .map(|tag| TagView {
            tag: tag.tag.clone(),
            pages: tag.pages,
            orders: tag.order_ids.len(),
            page: open
                .pictures
                .get(&tag.tag)
                .and_then(|seen| seen.page.clone()),
        })
        .collect()
}

/// The width a label page is drawn at for the prompt, in pixels.
const PAGE_WIDTH: u32 = 640;

/// Each unseen logo read back from the first page carrying it, with that page drawn whole, and
/// each unseen tag's first page, as PNG data URLs keyed by the logo's hash or the tag; a picture
/// is none when its page cannot be read.
pub(crate) fn read_pictures(worker: &PdfWorker, draft: &Draft) -> HashMap<String, Pictures> {
    let logos = draft.unseen_logos.iter().map(|logo| {
        let at = draft
            .pages
            .iter()
            .find(|(_, _, text)| text.logos.iter().any(|seen| seen.hash == logo.hash))
            .map(|(file, page, _)| (*file, *page));
        let pictures = Pictures {
            logo: at.and_then(|(file, page)| band(worker, draft, file, page, &logo.hash)),
            page: at.and_then(|(file, page)| page_of(worker, draft, file, page)),
        };
        (logo.hash.clone(), pictures)
    });
    let tags = draft.unseen_tags.iter().map(|tag| {
        let at = draft
            .copies
            .iter()
            .find(|copy| tag.order_ids.contains(&copy.order_id))
            // Counted from 1 on a copy, from 0 on a page.
            .map(|copy| (copy.input, usize::from(copy.page_start.saturating_sub(1))));
        let pictures = Pictures {
            logo: None,
            page: at.and_then(|(file, page)| page_of(worker, draft, file, page)),
        };
        (tag.tag.clone(), pictures)
    });
    logos.chain(tags).collect()
}

fn band(worker: &PdfWorker, draft: &Draft, file: usize, page: usize, hash: &str) -> Option<String> {
    band_picture(worker, draft.files.get(file)?.path.clone(), page, hash)
}

fn page_of(worker: &PdfWorker, draft: &Draft, file: usize, page: usize) -> Option<String> {
    page_picture(worker, draft.files.get(file)?.path.clone(), page)
}

/// The logo with byte hash `hash` on the 0-based `page` of `path`, as a PNG data URL.
pub(crate) fn band_picture(
    worker: &PdfWorker,
    path: PathBuf,
    page: usize,
    hash: &str,
) -> Option<String> {
    let hash = hash.to_string();
    let png = worker
        .run(move |pdfium| read::open(pdfium, &path)?.band_picture(page, &hash))
        .ok()?
        .ok()??;
    Some(data_url(&png))
}

/// The 0-based `page` of `path` drawn whole, as a PNG data URL.
pub(crate) fn page_picture(worker: &PdfWorker, path: PathBuf, page: usize) -> Option<String> {
    let png = worker
        .run(move |pdfium| read::open(pdfium, &path)?.page_png(page, PAGE_WIDTH))
        .ok()?
        .ok()??;
    Some(data_url(&png))
}

/// Apply the owner's answer about the image `hash` and return the read as it now is.
pub(super) fn answer_logo(
    state: &AppState,
    hash: &str,
    answer: &LogoAnswer,
) -> Result<ReadResult, String> {
    let (workflows, remembered) = remember_logo_answer(state, hash, answer)?;
    state.with_draft(|open| {
        if !remembered {
            open.skipped_logos.push(hash.to_string());
        }
        read_again(state, open, &workflows, remembered)
    })
}

/// Apply the owner's answer about the instant tag `tag` and return the read as it now is. A tag
/// is always a courier's: *Not a courier* is refused.
pub(super) fn answer_tag(
    state: &AppState,
    tag: &str,
    answer: &LogoAnswer,
) -> Result<ReadResult, String> {
    let (workflows, remembered) = remember_tag_answer(state, tag, answer)?;
    state.with_draft(|open| {
        if !remembered {
            open.skipped_tags.push(tag.to_string());
        }
        read_again(state, open, &workflows, remembered)
    })
}

/// The owner's answer about the image `hash` written into `parser.toml` (none for *I don't
/// know*): the rules as they now are, and whether anything was written. The logo prompt of a
/// read and Check data's both answer here.
pub(crate) fn remember_logo_answer(
    state: &AppState,
    hash: &str,
    answer: &LogoAnswer,
) -> Result<(Workflows, bool), String> {
    let program = state.program();
    let (_, workflows) = settings::workflows(program)?;
    let logo = match answer {
        LogoAnswer::Courier { name } => LogoIs::Courier(courier_code(&workflows, name)?),
        LogoAnswer::NotCourier => LogoIs::NotCourier,
        LogoAnswer::Skip => return Ok((workflows, false)),
    };
    let workflows = state.write_data(|_, _| {
        settings::change_parser(program, |parser, config| {
            remember_logo(parser, config, hash, &logo).map_err(|error| error.to_string())
        })
    })?;
    Ok((workflows, true))
}

/// The same for the instant tag `tag`. A tag is always a courier's: *Not a courier* is refused.
pub(crate) fn remember_tag_answer(
    state: &AppState,
    tag: &str,
    answer: &LogoAnswer,
) -> Result<(Workflows, bool), String> {
    let program = state.program();
    let (_, workflows) = settings::workflows(program)?;
    let courier = match answer {
        LogoAnswer::Courier { name } => courier_code(&workflows, name)?,
        LogoAnswer::NotCourier => return Err("An instant label's tag names its courier.".into()),
        LogoAnswer::Skip => return Ok((workflows, false)),
    };
    let workflows = state.write_data(|_, _| {
        settings::change_parser(program, |parser, config| {
            remember_tag(parser, config, tag, &courier).map_err(|error| error.to_string())
        })
    })?;
    Ok((workflows, true))
}

fn courier_code(workflows: &Workflows, name: &str) -> Result<CourierCode, String> {
    workflows
        .couriers
        .iter()
        .find(|courier| courier.name == name)
        .map(|courier| courier.code.clone())
        .ok_or_else(|| format!("There is no courier \"{name}\"."))
}

/// The read after an answer: the copies read again with the rules when they changed.
fn read_again(
    state: &AppState,
    open: &mut OpenDraft,
    workflows: &Workflows,
    changed: bool,
) -> Result<ReadResult, String> {
    if changed {
        open.draft
            .reclassify(workflows)
            .map_err(|error| error.to_string())?;
    }
    state.with_data(|data| {
        let day = data.open_day(open.date)?;
        Ok(read_result(open, day.files.day(), workflows))
    })
}

/// A PNG as a data URL (`data:image/png;base64,…`), for the prompt's `<img>`.
fn data_url(png: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64(png))
}

/// Standard base64 (RFC 4648, with padding); the app has no base64 dependency for this one use.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(ALPHABET[((n >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_is_the_standard_alphabet_with_padding() {
        for (bytes, text) in [
            (&b""[..], ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"foob", "Zm9vYg=="),
            (&[0xfb, 0xff][..], "+/8="),
        ] {
            assert_eq!(super::base64(bytes), text);
        }
    }
}
