//! Naming a copy's courier from its first page (courier.md), with the clue that named it, by the
//! label profiles that are on: a profile's logo and a tracking ID a profile of the same courier
//! reads must agree; a keyword stands in for the logo only on a page with no header image; a
//! tracking ID read after a caption is named by the caption. For a page left unnamed, the profiles
//! that are off are tried one at a time, as the owner asks.

use crate::ids::{CourierCode, OrderId, TrackingId};
use crate::label::{Caption, Form, LabelPart, Labelled, find_tracking_id, read_after_caption};
use crate::record::{CourierClue, CourierClueKind};
use crate::text::{LogoImage, PageText, Run};
use crate::workflows::{IdRule, Profile, Workflows};

/// The tracking-ID forms of a read, of the profiles that are on: those read anywhere on the page,
/// and per caption those read only right after it.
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
        for rule in workflows
            .profiles_on()
            .flat_map(|profile| &profile.tracking_ids)
        {
            let form = rule.form.form();
            let Some(caption) = &rule.caption else {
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
        label: &LabelPart,
        order_id: Option<&OrderId>,
    ) -> Option<(TrackingId, Option<&'a Caption>)> {
        let no_id = OrderId::new("");
        if let Some(id) = find_tracking_id(label, order_id.unwrap_or(&no_id), &self.anywhere) {
            return Some((id, None));
        }
        self.captioned.iter().find_map(|(caption, forms)| {
            let id = read_after_caption(label, caption, forms)?;
            Some((TrackingId::new(&id), Some(*caption)))
        })
    }
}

/// A profile that is on with the tracking rule of it that fits the page's tracking ID.
type Fit<'a> = (&'a Profile, &'a IdRule);

/// The profiles that are on whose rule read after `caption` (none: anywhere) fits `tracking_id`.
fn fits<'a>(
    workflows: &'a Workflows,
    tracking_id: &TrackingId,
    caption: Option<&Caption>,
) -> Vec<Fit<'a>> {
    (workflows.profiles_on())
        .filter_map(|profile| Some((profile, profile.fitting(tracking_id.as_str(), caption)?)))
        .collect()
}

/// The couriers of `fits`, each once, in order.
fn couriers_of<'a>(fits: impl IntoIterator<Item = &'a Profile>) -> Vec<&'a CourierCode> {
    let mut couriers: Vec<&CourierCode> = Vec::new();
    for profile in fits {
        if !couriers.contains(&&profile.courier) {
            couriers.push(&profile.courier);
        }
    }
    couriers
}

/// The courier of a label's first page and the clue that named it, from the tracking ID read on it
/// with the caption it was read after or, where none is read, the one the owner gave: a given ID
/// that fits no form leaves the logo alone to name it.
pub(super) fn name_label(
    workflows: &Workflows,
    label: &LabelPart,
    read: Option<(&TrackingId, Option<&Caption>)>,
    given: Option<&TrackingId>,
) -> (Option<CourierCode>, CourierClue) {
    let Some(given) = given.filter(|_| read.is_none()) else {
        let (id, caption) = read.unzip();
        return name_courier(workflows, label, id, caption.flatten());
    };
    let named = name_courier(workflows, label, Some(given), None);
    match (&named.0, logo_named(workflows, label)) {
        (None, Some((courier, clue))) => (Some(courier), clue),
        _ => named,
    }
}

/// A label profile that is off which would name a page were it on: its courier and name, and the
/// tracking ID the page reads with it on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisabledFit {
    pub courier: CourierCode,
    pub name: String,
    pub tracking_id: Option<TrackingId>,
}

/// The profiles that are off which, each switched on alone, name a label's first page with their
/// own courier, the page read as the reader reads it; `given` is the tracking ID the owner gave.
pub fn disabled_fits(
    workflows: &Workflows,
    page: &PageText,
    order_id: &OrderId,
    given: Option<&TrackingId>,
) -> Vec<DisabledFit> {
    let label = LabelPart::of(page);
    let mut on = workflows.clone();
    let mut found = Vec::new();
    for at in 0..on.profiles.len() {
        if on.profiles[at].enabled {
            continue;
        }
        on.profiles[at].enabled = true;
        let read = TrackingForms::of(&on).read(&label, Some(order_id));
        let read_ref = read.as_ref().map(|(id, caption)| (id, *caption));
        let (courier, _) = name_label(&on, &label, read_ref, given);
        let profile = &on.profiles[at];
        if courier.as_ref() == Some(&profile.courier) {
            found.push(DisabledFit {
                courier: profile.courier.clone(),
                name: profile.name.clone(),
                tracking_id: read.map(|(id, _)| id).or_else(|| given.cloned()),
            });
        }
        on.profiles[at].enabled = false;
    }
    found
}

/// The courier of a page and the clue that named it; `None` and a clue of kind `none` when the
/// clues do not agree. `caption`: the caption the tracking ID was read after.
fn name_courier(
    workflows: &Workflows,
    label: &LabelPart,
    tracking_id: Option<&TrackingId>,
    caption: Option<&Caption>,
) -> (Option<CourierCode>, CourierClue) {
    let none = (None, clue(CourierClueKind::None, None, None));
    let Some(tracking_id) = tracking_id else {
        return none;
    };
    if let Some(caption) = caption {
        return captioned_courier(workflows, label, tracking_id, caption).unwrap_or(none);
    }
    let candidates = fits(workflows, tracking_id, None);
    let named = |(profile, rule): &Fit<'_>, kind, value| {
        let form = Some(rule.form.source.clone());
        (Some(profile.courier.clone()), clue(kind, value, form))
    };
    if !label.page.logos.is_empty() {
        return match logo_courier(workflows, &label.page.logos) {
            Some(Named::Courier(by_logo, kind, value)) => (candidates.iter())
                .find(|(c, _)| c.courier == by_logo.courier)
                .map_or(none.clone(), |fit| named(fit, kind, Some(value))),
            _ => none,
        };
    }
    // No header image at all: a keyword stands in for the logo.
    let keywords = Keywords::of(label);
    for fit in &candidates {
        if let Some(text) = keywords.found(fit.0) {
            return named(fit, CourierClueKind::Text, Some(text.clone()));
        }
    }
    // A lettered form that fits one courier names it; a bare-number form never does.
    if let ([_], Some(first)) = (
        couriers_of(candidates.iter().map(|fit| fit.0)).as_slice(),
        candidates.first(),
    ) {
        let lettered = (first.1.form.source).starts_with(|c: char| c.is_ascii_alphabetic());
        if lettered {
            return named(first, CourierClueKind::Form, None);
        }
    }
    none
}

/// The courier of a tracking ID read after `caption`, of the profiles with that caption whose form
/// fits: the one a header image names, else the one whose keyword the page prints, else the one
/// with no keywords. A header image naming a courier without the caption names none, and so do two
/// couriers' keywords.
fn captioned_courier(
    workflows: &Workflows,
    label: &LabelPart,
    tracking_id: &TrackingId,
    caption: &Caption,
) -> Option<(Option<CourierCode>, CourierClue)> {
    let candidates = fits(workflows, tracking_id, Some(caption));
    let named = |(profile, rule): &Fit<'_>, kind, value| {
        let form = Some(rule.form.source.clone());
        Some((Some(profile.courier.clone()), clue(kind, value, form)))
    };
    match logo_courier(workflows, &label.page.logos) {
        Some(Named::Courier(by_logo, kind, value)) => {
            let found = candidates
                .iter()
                .find(|(c, _)| c.courier == by_logo.courier)?;
            return named(found, kind, Some(value));
        }
        Some(Named::Conflict) => return None,
        None => {}
    }
    let keywords = Keywords::of(label);
    let by_text: Vec<(&Fit<'_>, &String)> = (candidates.iter())
        .filter_map(|fit| keywords.found(fit.0).map(|text| (fit, text)))
        .collect();
    match (
        couriers_of(by_text.iter().map(|(fit, _)| fit.0)).as_slice(),
        by_text.first(),
    ) {
        ([_], Some((found, text))) => {
            return named(found, CourierClueKind::Text, Some((*text).clone()));
        }
        ([], _) => {}
        _ => return None,
    }
    let plain: Vec<&Fit<'_>> = (candidates.iter())
        .filter(|(profile, _)| profile.keywords.is_empty())
        .collect();
    match (
        couriers_of(plain.iter().map(|fit| fit.0)).as_slice(),
        plain.first(),
    ) {
        ([_], Some(found)) => named(found, CourierClueKind::Caption, Some(caption.words.clone())),
        _ => None,
    }
}

/// The courier a page's header images name, when they name exactly one: a copy whose tracking ID
/// the owner gave takes it, as the given ID may fit no form.
pub(super) fn logo_named(
    workflows: &Workflows,
    label: &LabelPart,
) -> Option<(CourierCode, CourierClue)> {
    match logo_courier(workflows, &label.page.logos)? {
        Named::Courier(profile, kind, value) => {
            Some((profile.courier.clone(), clue(kind, Some(value), None)))
        }
        Named::Conflict => None,
    }
}

/// What a page's clues say when they name no courier, for the owner's question: the couriers its
/// header images name, each once in the order printed (two when they disagree), and the couriers
/// a tracking-ID form of `tracking_id` fits.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct CourierDoubt {
    pub logos: Vec<CourierCode>,
    pub forms: Vec<CourierCode>,
}

/// What a label leaves open about its courier: one rule for the read's report and questions and
/// for the problems a save keeps ([`Copy::courier_problem`](super::Copy::courier_problem)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CourierProblem {
    /// It carries a header image the rules do not know: the logo's problem, not its courier's.
    UnknownLogo,
    /// No clue points to a courier, or the clues point to one courier alone that did not decide it.
    Unknown,
    /// The clues point to two or more different couriers: the copy's doubt says which.
    Conflict,
}

pub fn courier_doubt(
    workflows: &Workflows,
    page: &impl Labelled,
    tracking_id: &TrackingId,
) -> CourierDoubt {
    let label = page.label();
    // On a page with no header image, the keyword that stands in for a logo says it.
    let printed = || {
        let keywords = Keywords::of(&label);
        (workflows.profiles_on())
            .find(|profile| keywords.found(profile).is_some())
            .map(|profile| profile.courier.clone())
    };
    let logos = if label.page.logos.is_empty() {
        printed().into_iter().collect()
    } else {
        let mut named: Vec<CourierCode> = Vec::new();
        for (profile, ..) in label
            .page
            .logos
            .iter()
            .filter_map(|image| image_profile(workflows, image))
        {
            if !named.contains(&profile.courier) {
                named.push(profile.courier.clone());
            }
        }
        named
    };
    let fitting =
        (workflows.profiles_on()).filter(|profile| profile.fits_any(tracking_id.as_str()));
    CourierDoubt {
        logos,
        forms: couriers_of(fitting).into_iter().cloned().collect(),
    }
}

/// The runs of a page's label part, where a profile's keywords are looked for: never the product
/// rows or the buyer's message, which may print any word.
struct Keywords<'a> {
    runs: &'a [Run],
}

impl<'a> Keywords<'a> {
    fn of(label: &'a LabelPart) -> Self {
        Self {
            runs: &label.page.runs,
        }
    }

    /// The first of a profile's keywords the label part prints whole, as written.
    fn found<'p>(&self, profile: &'p Profile) -> Option<&'p String> {
        (profile.keywords.iter())
            .find(|word| self.runs.iter().any(|run| holds_word(&run.text, word)))
    }
}

/// Whether `text` holds `word` whole, upper and lower case as written: not as a piece of a longer
/// word or code (`GKS` is not in `GKS-01`, `XGKS` or `GKS_A`). A dot is no part of a word, so
/// `jet.co.id` is in `www.jet.co.id`.
fn holds_word(text: &str, word: &str) -> bool {
    let joins = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_');
    !word.is_empty()
        && text.match_indices(word).any(|(at, _)| {
            !joins(text[..at].chars().next_back()) && !joins(text[at + word.len()..].chars().next())
        })
}

fn clue(kind: CourierClueKind, value: Option<String>, form: Option<String>) -> CourierClue {
    CourierClue { kind, value, form }
}

/// What the page's header images say.
enum Named<'a> {
    /// One courier, by the bytes (`logo`) or the appearance (`shape`) of a profile's logo.
    Courier(&'a Profile, CourierClueKind, String),
    /// Two images naming different couriers: nothing can be named.
    Conflict,
}

/// The courier the page's header images name, by the profiles that are on: each image by the hash
/// of its bytes, else of its appearance (a masked logo). An image answered *Not a courier* says
/// nothing.
fn logo_courier<'a>(workflows: &'a Workflows, logos: &[LogoImage]) -> Option<Named<'a>> {
    let mut named: Option<Named<'a>> = None;
    for (profile, kind, value) in logos
        .iter()
        .filter_map(|image| image_profile(workflows, image))
    {
        named = match named {
            Some(Named::Courier(other, ..)) if other.courier != profile.courier => {
                Some(Named::Conflict)
            }
            Some(Named::Conflict) => Some(Named::Conflict),
            _ => Some(Named::Courier(profile, kind, value)),
        };
    }
    named
}

/// The profile that is on whose logo `image` is, by its bytes, else by its appearance; none for an
/// image `not_courier` holds or no profile knows.
fn image_profile<'a>(
    workflows: &'a Workflows,
    image: &LogoImage,
) -> Option<(&'a Profile, CourierClueKind, String)> {
    let held = |profile: &Profile, hash: &str| profile.logos.iter().any(|logo| logo.hash == hash);
    let appearance = image.appearance.as_deref();
    let not_courier = (workflows.not_courier_logos.iter())
        .any(|known| known.hash == image.hash || Some(known.hash.as_str()) == appearance);
    if not_courier {
        return None;
    }
    let by_bytes = (workflows.profiles_on())
        .find(|profile| held(profile, &image.hash))
        .map(|profile| (profile, CourierClueKind::Logo, image.hash.clone()));
    by_bytes.or_else(|| {
        let appearance = appearance?;
        (workflows.profiles_on())
            .find(|profile| held(profile, appearance))
            .map(|profile| (profile, CourierClueKind::Shape, appearance.to_string()))
    })
}

#[cfg(test)]
mod tests {
    use super::holds_word;

    #[test]
    fn a_keyword_is_found_whole_and_as_written() {
        assert!(holds_word("GKS", "GKS"));
        assert!(holds_word("Order GKS", "GKS"));
        assert!(holds_word("www.jet.co.id", "jet.co.id"));
        assert!(!holds_word("GKS-01", "GKS"));
        assert!(!holds_word("XGKS", "GKS"));
        assert!(!holds_word("GKS_A", "GKS"));
        assert!(!holds_word("gks", "GKS"));
        assert!(!holds_word("GKS", ""));
    }
}
