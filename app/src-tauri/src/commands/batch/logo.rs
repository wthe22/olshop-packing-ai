//! The logo prompt (new-batch.md): the header images the rules do not know, each with the logo as
//! printed and the label page it is on, and the owner's answer written into
//! `parser.toml`, after which the draft's copies are read again with the rules it now holds.

use std::collections::HashMap;
use std::path::PathBuf;

use packing_batch::Draft;
use packing_engine::ids::CourierCode;
use packing_engine::label::guess_tracking_id;
use packing_engine::orders::LogoAnswer;
use packing_engine::workflows::{
    LogoEdit, LogoIs, Profile, ProfileEdit, Workflows, add_profile, remember_logo,
    tracking_form_profile,
};
use packing_pdf::read;
use packing_pdf::worker::PdfWorker;

use crate::settings;
use crate::{AppState, OpenDraft, Pictures};

use super::read::read_result;
use super::views::{LogoView, ReadResult};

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
                .and_then(|(file, page, text)| {
                    // The page carrying the logo starts a copy (pages count from 0, copies from 1).
                    let order_id = open
                        .draft
                        .copies
                        .iter()
                        .find(|copy| {
                            copy.input == *file && usize::from(copy.page_start) == page + 1
                        })
                        .map(|copy| &copy.order_id);
                    guess_tracking_id(text, order_id)
                }),
            files: logo_files(open, &logo.hash),
        })
        .collect()
}

/// The inputs with a page that carries the logo `hash`, in reading order.
fn logo_files(open: &OpenDraft, hash: &str) -> Vec<usize> {
    let mut files: Vec<usize> = (open.draft.pages.iter())
        .filter(|(_, _, text)| text.logos.iter().any(|seen| seen.hash == hash))
        .map(|(file, _, _)| *file)
        .collect();
    files.sort_unstable();
    files.dedup();
    files
}

/// The width a label page is drawn at for the prompt, in pixels.
pub(crate) const PAGE_WIDTH: u32 = 640;

/// Each unseen logo read back from the first page carrying it, with that page drawn whole, as PNG
/// data URLs keyed by the logo's hash; a picture is none when its page cannot be read.
pub(crate) fn read_pictures(worker: &PdfWorker, draft: &Draft) -> HashMap<String, Pictures> {
    draw_pictures(worker, draft, |_| true)
}

/// The pictures of the unseen logos an answer's read brought up, those drawn before kept: a page
/// given its Order ID may carry a logo no read had counted.
pub(super) fn draw_new_pictures(state: &AppState, open: &mut OpenDraft) {
    let pictures = &open.pictures;
    let new = |hash: &str| !pictures.contains_key(hash);
    if open.draft.unseen_logos.iter().all(|logo| !new(&logo.hash)) {
        return;
    }
    let drawn = state
        .with_any_worker(|worker| worker.map(|worker| draw_pictures(worker, &open.draft, new)));
    open.pictures.extend(drawn.unwrap_or_default());
}

fn draw_pictures(
    worker: &PdfWorker,
    draft: &Draft,
    wanted: impl Fn(&str) -> bool,
) -> HashMap<String, Pictures> {
    draft
        .unseen_logos
        .iter()
        .filter(|logo| wanted(&logo.hash))
        .map(|logo| {
            let at = draft
                .pages
                .iter()
                .find(|(_, _, text)| text.logos.iter().any(|seen| seen.hash == logo.hash))
                .map(|(file, page, _)| (*file, *page));
            let pictures = Pictures {
                logo: at.and_then(|(file, page)| band(worker, draft, file, page, &logo.hash)),
                page: at.and_then(|(file, page)| page_of(worker, draft, file, page, &logo.hash)),
            };
            (logo.hash.clone(), pictures)
        })
        .collect()
}

fn band(worker: &PdfWorker, draft: &Draft, file: usize, page: usize, hash: &str) -> Option<String> {
    band_picture(worker, draft.files.get(file)?.path.clone(), page, hash)
}

fn page_of(
    worker: &PdfWorker,
    draft: &Draft,
    file: usize,
    page: usize,
    hash: &str,
) -> Option<String> {
    page_picture(
        worker,
        draft.files.get(file)?.path.clone(),
        page,
        PAGE_WIDTH,
        Some(hash),
    )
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

/// The 0-based `page` of `path` drawn whole, `width` pixels wide, as a PNG data URL, with a box round the header image
/// with byte hash `mark`, the logo a question asks about.
pub(crate) fn page_picture(
    worker: &PdfWorker,
    path: PathBuf,
    page: usize,
    width: u32,
    mark: Option<&str>,
) -> Option<String> {
    let mark = mark.map(str::to_string);
    let png = worker
        .run(move |pdfium| read::open(pdfium, &path)?.page_png(page, width, mark.as_deref()))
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
    state.with_draft(|open| read_again(state, open, &workflows, remembered))
}

/// The owner's answer about the image `hash` written into `parser.toml` (none for *I don't
/// know*): the rules as they now are, and whether anything was written. The logo prompt of a
/// read and Check data's both answer here. A courier with no profile is answered under the name
/// its new profile gets, which is made holding the logo.
pub(crate) fn remember_logo_answer(
    state: &AppState,
    hash: &str,
    answer: &LogoAnswer,
) -> Result<(Workflows, bool), String> {
    let program = state.program();
    let (_, workflows) = settings::workflows(program)?;
    let logo = match answer {
        LogoAnswer::Profile { courier, name } => {
            let courier = CourierCode::new(courier);
            let on = |profile: &&Profile| profile.courier == courier && &profile.name == name;
            if workflows.profiles_on().find(on).is_none() {
                let none = !(workflows.profiles.iter()).any(|profile| profile.courier == courier);
                let made = (workflows.courier(&courier).is_some() && none)
                    && tracking_form_profile(&workflows, &courier) == (name.clone(), true);
                if !made {
                    return Err(format!("There is no label profile \"{name}\"."));
                }
                return made_profile(state, &courier, name, hash);
            }
            LogoIs::Profile {
                courier,
                name: name.clone(),
            }
        }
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

/// The courier's new profile `name` made in `parser.toml` with the logo `hash` as its only rule.
fn made_profile(
    state: &AppState,
    courier: &CourierCode,
    name: &str,
    hash: &str,
) -> Result<(Workflows, bool), String> {
    let edit = ProfileEdit {
        name: name.to_string(),
        courier: courier.clone(),
        logos: vec![LogoEdit {
            hash: hash.to_string(),
            description: String::new(),
        }],
        tracking_ids: Vec::new(),
        keywords: Vec::new(),
        enabled: true,
    };
    let program = state.program();
    let workflows = state.write_data(|_, _| {
        settings::change_parser(program, |parser, config| {
            add_profile(parser, config, &edit).map_err(|error| error.to_string())
        })
    })?;
    Ok((workflows, true))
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
        draw_new_pictures(state, open);
    }
    state.with_data(|data| {
        let day = data.open_day(open.date)?;
        Ok(read_result(open, (&day.folder, day.files.day()), workflows))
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
