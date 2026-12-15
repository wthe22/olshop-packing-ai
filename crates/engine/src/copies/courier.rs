//! Naming a copy's courier from its first page (courier.md), with the clue that named it: the
//! logo and the tracking-ID form must agree; text stands in for the logo only on a page with no
//! header image; an instant-service label is named by its service tag.

use std::sync::OnceLock;

use regex::Regex;

use crate::ids::{CourierCode, TrackingId};
use crate::label::{is_instant, whitespace_re};
use crate::record::{CourierClue, CourierClueKind};
use crate::text::{LogoImage, PageText};
use crate::workflows::{Classifier, Workflows};

/// How far down from the top of the page the header band reaches, in points.
const BAND_POINTS: f64 = 40.0;

/// The courier of a page and the clue that named it; `None` and a clue of kind `none` when the
/// clues do not agree.
pub(super) fn name_courier(
    workflows: &Workflows,
    page: &PageText,
    tracking_id: Option<&TrackingId>,
) -> (Option<CourierCode>, CourierClue) {
    let none = (None, clue(CourierClueKind::None, None, None));
    let named_logo = logo_courier(workflows, &page.logos);
    if tracking_id.is_none() && is_instant(&page.text) {
        if let Some(Named::Courier(..)) = named_logo {
            return none;
        }
        return instant_courier(workflows, page).unwrap_or(none);
    }
    let Some(tracking_id) = tracking_id else {
        return none;
    };
    let candidates: Vec<&Classifier> = workflows
        .classifiers
        .iter()
        .filter(|c| {
            c.tracking_id
                .as_ref()
                .is_some_and(|f| f.matches(tracking_id.as_str()))
        })
        .collect();
    let form = |classifier: &Classifier| {
        classifier
            .tracking_id
            .as_ref()
            .map(|form| form.source.clone())
    };
    if !page.logos.is_empty() {
        return match named_logo {
            Some(Named::Courier(classifier, kind, value)) => candidates
                .iter()
                .find(|c| c.courier == classifier.courier)
                .map_or(none.clone(), |c| {
                    (Some(c.courier.clone()), clue(kind, Some(value), form(c)))
                }),
            _ => none,
        };
    }
    // No header image at all: printed text stands in for the logo.
    let printed = Printed::of(page);
    for classifier in &candidates {
        if let Some(text) = printed.found(classifier) {
            let found = clue(CourierClueKind::Text, Some(text.clone()), form(classifier));
            return (Some(classifier.courier.clone()), found);
        }
    }
    // A lettered form that fits one courier names it; a bare-number form never does.
    if let [only] = candidates.as_slice() {
        let lettered =
            form(only).is_some_and(|source| source.starts_with(|c: char| c.is_ascii_alphabetic()));
        if lettered {
            return (
                Some(only.courier.clone()),
                clue(CourierClueKind::Form, None, form(only)),
            );
        }
    }
    none
}

/// The courier a page's header images name, when they name exactly one: a copy whose tracking ID
/// the owner gave takes it, as the given ID may fit no form.
pub(super) fn logo_named(
    workflows: &Workflows,
    page: &PageText,
) -> Option<(CourierCode, CourierClue)> {
    match logo_courier(workflows, &page.logos)? {
        Named::Courier(classifier, kind, value) => {
            Some((classifier.courier.clone(), clue(kind, Some(value), None)))
        }
        Named::Conflict => None,
    }
}

/// What a page's clues say when they name no courier, for the owner's question: the courier its
/// header images name, if exactly one, and the couriers whose tracking-ID form `tracking_id` fits.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CourierDoubt {
    pub logo: Option<CourierCode>,
    pub forms: Vec<CourierCode>,
}

pub fn courier_doubt(
    workflows: &Workflows,
    page: &PageText,
    tracking_id: &TrackingId,
) -> CourierDoubt {
    // On a page with no header image, the printed text that stands in for a logo says it.
    let printed = || {
        let printed = Printed::of(page);
        (workflows.classifiers.iter())
            .find(|classifier| printed.found(classifier).is_some())
            .map(|classifier| classifier.courier.clone())
    };
    let logo = if page.logos.is_empty() {
        printed()
    } else {
        logo_named(workflows, page).map(|(courier, _)| courier)
    };
    CourierDoubt {
        logo,
        forms: workflows
            .classifiers
            .iter()
            .filter(|c| {
                c.tracking_id
                    .as_ref()
                    .is_some_and(|form| form.matches(tracking_id.as_str()))
            })
            .map(|c| c.courier.clone())
            .collect(),
    }
}

/// A page's text as a courier's printed text is looked for in it: lower-case, and also without
/// whitespace, as a site name may be broken over runs.
struct Printed {
    lowered: String,
    collapsed: String,
}

impl Printed {
    fn of(page: &PageText) -> Self {
        Self {
            lowered: page.text.to_lowercase(),
            collapsed: whitespace_re().replace_all(&page.text, "").to_lowercase(),
        }
    }

    /// The first of a courier's printed texts on the page.
    fn found<'a>(&self, classifier: &'a Classifier) -> Option<&'a String> {
        classifier.text.iter().find(|text| {
            let text = text.to_lowercase();
            self.lowered.contains(&text) || self.collapsed.contains(&text)
        })
    }
}

fn clue(kind: CourierClueKind, value: Option<String>, form: Option<String>) -> CourierClue {
    CourierClue { kind, value, form }
}

/// What the page's header images say.
enum Named<'a> {
    /// One courier, by the bytes (`logo`) or the appearance (`shape`) of its logo.
    Courier(&'a Classifier, CourierClueKind, String),
    /// Two images naming different couriers: nothing can be named.
    Conflict,
}

fn logo_courier<'a>(workflows: &'a Workflows, logos: &[LogoImage]) -> Option<Named<'a>> {
    let mut named: Option<Named<'a>> = None;
    for image in logos {
        let not_courier = workflows
            .not_courier_logos
            .iter()
            .any(|known| known == &image.hash || image.appearance.as_ref() == Some(known));
        if not_courier {
            continue;
        }
        let by_bytes = workflows
            .classifiers
            .iter()
            .find(|c| c.logos.contains(&image.hash))
            .map(|c| (c, CourierClueKind::Logo, image.hash.clone()));
        let found = by_bytes.or_else(|| {
            let appearance = image.appearance.as_ref()?;
            workflows
                .classifiers
                .iter()
                .find(|c| c.shapes.contains(appearance))
                .map(|c| (c, CourierClueKind::Shape, appearance.clone()))
        });
        let Some((classifier, kind, value)) = found else {
            continue;
        };
        named = match named {
            Some(Named::Courier(other, ..)) if other.courier != classifier.courier => {
                Some(Named::Conflict)
            }
            Some(Named::Conflict) => Some(Named::Conflict),
            _ => Some(Named::Courier(classifier, kind, value)),
        };
    }
    named
}

fn pickup_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    // Two capital letters and four digits on the TikTok and Tokopedia labels, two digits and two
    // capital letters on the Shopee-style one.
    R.get_or_init(|| Regex::new(r"^([A-Z]{2}\d{4}|\d{2}[A-Z]{2})$").expect("built-in pickup regex"))
}

/// How far from the caption's line the pickup code may sit, in points: it is printed beside it
/// in large type.
const PICKUP_REACH: f64 = 30.0;

/// The pickup code of an instant-service label: printed after its `Kode Pengambilan` caption in
/// the caption's own run (the Shopee-style label), or as a run of its own beside it.
pub(super) fn pickup_code(page: &PageText) -> Option<String> {
    let caption = page.runs.iter().find(|run| {
        whitespace_re()
            .replace_all(&run.text, "")
            .contains("KodePengambilan")
    })?;
    let inline = caption
        .text
        .split_once("Pengambilan")
        .map(|(_, rest)| rest.trim_start_matches(':').trim());
    if let Some(code) = inline.filter(|code| pickup_re().is_match(code)) {
        return Some(code.to_string());
    }
    page.runs
        .iter()
        .find(|run| {
            (run.y - caption.y).abs() <= PICKUP_REACH && pickup_re().is_match(run.text.trim())
        })
        .map(|run| run.text.trim().to_string())
}

/// An instant label's service tag, printed top right: the last word of the header band's
/// rightmost run.
pub(super) fn instant_tag(page: &PageText) -> Option<String> {
    let band = page.height - BAND_POINTS;
    page.runs
        .iter()
        .filter(|run| run.y >= band && !run.text.trim().is_empty())
        .max_by(|a, b| a.x.total_cmp(&b.x))
        .and_then(|run| run.text.split_whitespace().last())
        .map(str::to_string)
}

/// The courier whose `instant_tags` hold a word of the page's header band.
fn instant_courier(
    workflows: &Workflows,
    page: &PageText,
) -> Option<(Option<CourierCode>, CourierClue)> {
    let band = page.height - BAND_POINTS;
    let words = page
        .runs
        .iter()
        .filter(|run| run.y >= band)
        .flat_map(|run| run.text.split_whitespace());
    for word in words {
        if let Some(classifier) = workflows
            .classifiers
            .iter()
            .find(|c| c.instant_tags.iter().any(|tag| tag == word))
        {
            let found = clue(CourierClueKind::Tag, Some(word.to_string()), None);
            return Some((Some(classifier.courier.clone()), found));
        }
    }
    None
}
