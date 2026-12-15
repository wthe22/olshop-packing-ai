//! Naming a copy's courier from its first page (courier.md), with the clue that named it: the
//! logo and the tracking-ID form must agree; text stands in for the logo only on a page with no
//! header image; a tracking ID read after a caption is named by the caption.

use crate::ids::{CourierCode, OrderId, TrackingId};
use crate::label::{Caption, Form, find_tracking_id, read_after_caption, whitespace_re};
use crate::record::{CourierClue, CourierClueKind};
use crate::text::{LogoImage, PageText};
use crate::workflows::{Classifier, IdForm, Workflows};

/// The tracking-ID forms of a read: those read anywhere on the page, and per caption those read
/// only right after it.
pub(super) struct TrackingForms<'a> {
    anywhere: Vec<Form<'a>>,
    captioned: Vec<(&'a Caption, Vec<Form<'a>>)>,
}

impl<'a> TrackingForms<'a> {
    pub(super) fn of(workflows: &'a Workflows) -> Self {
        let mut forms = Self {
            anywhere: Vec::new(),
            captioned: Vec::new(),
        };
        for classifier in &workflows.classifiers {
            let Some(form) = classifier.tracking_id.as_ref().map(IdForm::form) else {
                continue;
            };
            let Some(caption) = &classifier.tracking_caption else {
                forms.anywhere.push(form);
                continue;
            };
            match (forms.captioned.iter_mut()).find(|(known, _)| known.words == caption.words) {
                Some((_, held)) => held.push(form),
                None => forms.captioned.push((caption, vec![form])),
            }
        }
        forms
    }

    /// The page's tracking ID: a token a form read anywhere fits, else the ID after a caption, with
    /// that caption.
    pub(super) fn read(
        &self,
        page: &PageText,
        order_id: Option<&OrderId>,
    ) -> Option<(TrackingId, Option<&'a Caption>)> {
        let no_id = OrderId::new("");
        if let Some(id) = find_tracking_id(&page.text, order_id.unwrap_or(&no_id), &self.anywhere) {
            return Some((id, None));
        }
        self.captioned.iter().find_map(|(caption, forms)| {
            let id = read_after_caption(page, caption, forms)?;
            Some((TrackingId::new(&id), Some(*caption)))
        })
    }
}

/// The courier of a page and the clue that named it; `None` and a clue of kind `none` when the
/// clues do not agree. `caption`: the caption the tracking ID was read after.
pub(super) fn name_courier(
    workflows: &Workflows,
    page: &PageText,
    tracking_id: Option<&TrackingId>,
    caption: Option<&Caption>,
) -> (Option<CourierCode>, CourierClue) {
    let none = (None, clue(CourierClueKind::None, None, None));
    let Some(tracking_id) = tracking_id else {
        return none;
    };
    if let Some(caption) = caption {
        return captioned_courier(workflows, page, tracking_id, caption).unwrap_or(none);
    }
    let named_logo = logo_courier(workflows, &page.logos);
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

/// The courier of a tracking ID read after `caption`, of those with that caption whose form fits:
/// the one a header image names, else the one whose text the page prints, else the one with no
/// text. A header image naming a courier without the caption names none, and so do two texts.
fn captioned_courier(
    workflows: &Workflows,
    page: &PageText,
    tracking_id: &TrackingId,
    caption: &Caption,
) -> Option<(Option<CourierCode>, CourierClue)> {
    let candidates: Vec<&Classifier> = (workflows.classifiers.iter())
        .filter(|c| (c.tracking_caption.as_ref()).is_some_and(|own| own.words == caption.words))
        .filter(|c| (c.tracking_id.as_ref()).is_some_and(|f| f.matches(tracking_id.as_str())))
        .collect();
    let named = |classifier: &Classifier, kind, value| {
        let form = classifier
            .tracking_id
            .as_ref()
            .map(|form| form.source.clone());
        Some((Some(classifier.courier.clone()), clue(kind, value, form)))
    };
    match logo_courier(workflows, &page.logos) {
        Some(Named::Courier(by_logo, kind, value)) => {
            let found = candidates.iter().find(|c| c.courier == by_logo.courier)?;
            return named(found, kind, Some(value));
        }
        Some(Named::Conflict) => return None,
        None => {}
    }
    let printed = Printed::of(page);
    let by_text: Vec<(&Classifier, &String)> = (candidates.iter())
        .filter_map(|c| printed.found(c).map(|text| (*c, text)))
        .collect();
    match by_text.as_slice() {
        [(found, text)] => return named(found, CourierClueKind::Text, Some((*text).clone())),
        [] => {}
        _ => return None,
    }
    match candidates
        .iter()
        .filter(|c| c.text.is_empty())
        .collect::<Vec<_>>()
        .as_slice()
    {
        [found] => named(found, CourierClueKind::Caption, Some(caption.words.clone())),
        _ => None,
    }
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
