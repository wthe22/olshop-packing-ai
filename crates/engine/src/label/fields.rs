//! The label fields read from a page's text: the Order IDs and the tracking ID.

use regex::Regex;

use super::caption::{Caption, after_caption};
use super::part::{LabelPart, Labelled};
use crate::ids::{OrderId, TrackingId};
use crate::text::{PageText, spaceless};

/// The characters trimmed from both ends of a tracking token.
pub(super) const TOKEN_TRIM: &str = " \t.,;:";

/// The `(?<!\d)` lookbehind of a form that starts with a digit: a left neighbour that is a digit
/// rejects the match.
pub(super) fn has_digit_left(text: &str, start: usize) -> bool {
    text[..start]
        .chars()
        .next_back()
        .is_some_and(|c| c.is_numeric())
}

/// The `(?!\d)` lookahead of a form: a right neighbour that is a digit rejects it.
pub(super) fn has_digit_right(text: &str, end: usize) -> bool {
    text[end..].chars().next().is_some_and(|c| c.is_numeric())
}

/// How an Order ID is read: with no caption, a token its form fits anywhere on the label part; with
/// one, the ID right after the caption.
pub struct OrderIdRule<'a> {
    pub caption: Option<&'a Caption>,
    pub form: Form<'a>,
}

/// The Order IDs on a page, the main one first; empty when it prints none. The first of `rules`, in
/// order, that finds one in the page's label part names them all: a label for two orders prints both,
/// the main one most often, as the slip repeats it.
pub fn find_order_ids(page: &impl Labelled, rules: &[OrderIdRule<'_>]) -> Vec<OrderId> {
    let label = page.label();
    (rules.iter())
        .map(|rule| {
            let form = std::slice::from_ref(&rule.form);
            match rule.caption {
                None => form_tokens(&label, &[], form),
                Some(caption) => Vec::from_iter(after_caption(&label, caption, form)),
            }
        })
        .find(|ids| !ids.is_empty())
        .unwrap_or_default()
        .iter()
        .map(OrderId::new)
        .collect()
}

/// The main Order ID on a page, or `None`.
pub fn find_order_id(page: &impl Labelled, rules: &[OrderIdRule<'_>]) -> Option<OrderId> {
    find_order_ids(page, rules).into_iter().next()
}

fn bump(counts: &mut Vec<(String, usize)>, token: &str) {
    if let Some(entry) = counts.iter_mut().find(|(t, _)| t == token) {
        entry.1 += 1;
    } else {
        counts.push((token.to_string(), 1));
    }
}

fn most_frequent(counts: &[(String, usize)]) -> Option<&str> {
    let mut best: Option<&(String, usize)> = None;
    for entry in counts {
        if best.is_none_or(|b| entry.1 > b.1) {
            best = Some(entry);
        }
    }
    best.map(|(token, _)| token.as_str())
}

/// One tracking-ID form, matched fully against a token and unanchored against the
/// whitespace-collapsed text.
pub struct Form<'a> {
    pub full: &'a Regex,
    pub unanchored: &'a Regex,
}

/// The most frequent token of the page's label part that one of `forms` matches fully and that is
/// none of its `order_ids`, `None` when none does. The owner's file decides which forms name a
/// courier, so a form added there is read without a program change.
pub fn find_tracking_id(
    page: &impl Labelled,
    order_ids: &[OrderId],
    forms: &[Form<'_>],
) -> Option<TrackingId> {
    let found = form_tokens(&page.label(), order_ids, forms);
    found.first().map(TrackingId::new)
}

/// The tokens of the text the label part prints, none of `except`, that one of `forms` matches
/// fully; else such matches in the whitespace-collapsed text, never one inside an ID of `except`
/// there: a short form fits a piece of an Order ID. The most frequent first, the others as printed.
fn form_tokens(label: &LabelPart, except: &[OrderId], forms: &[Form<'_>]) -> Vec<String> {
    if forms.is_empty() {
        return Vec::new();
    }
    let excepted = |token: &str| except.iter().any(|id| id.as_str() == token);
    let text = &label.page.text;
    let mut counts: Vec<(String, usize)> = Vec::new();
    for raw in text.split_whitespace() {
        let token = raw.trim_matches(|c| TOKEN_TRIM.contains(c));
        if token.is_empty() || excepted(token) || !label.prints(token) {
            continue;
        }
        if forms.iter().any(|form| form.full.is_match(token)) {
            bump(&mut counts, token);
        }
    }
    if counts.is_empty() {
        // Spaced-out IDX/Tokopedia pages: the tracking ID is only whole in the collapsed text.
        let collapsed = spaceless(text);
        let inside_except = |start: usize, end: usize| {
            except.iter().map(OrderId::as_str).any(|id| {
                (collapsed.match_indices(id)).any(|(at, _)| at <= start && end <= at + id.len())
            })
        };
        for form in forms {
            for m in form.unanchored.find_iter(&collapsed) {
                // A match that starts with a digit is never the tail of a longer number, whatever
                // the form starts with: `\d{2}[A-Z]{2}` after another branch.
                let starts_digit = m.as_str().starts_with(|c: char| c.is_ascii_digit());
                if starts_digit && has_digit_left(&collapsed, m.start()) {
                    continue;
                }
                if has_digit_right(&collapsed, m.end()) || inside_except(m.start(), m.end()) {
                    continue;
                }
                if !excepted(m.as_str()) && label.prints(m.as_str()) {
                    bump(&mut counts, m.as_str());
                }
            }
        }
    }
    let Some(first) = most_frequent(&counts).map(str::to_string) else {
        return Vec::new();
    };
    let others = counts.into_iter().map(|(token, _)| token);
    let others = others.filter(|token| *token != first).collect::<Vec<_>>();
    std::iter::once(first).chain(others).collect()
}

/// The token most like a tracking ID on a page whose courier no form names, for the owner to make
/// a form from: the most frequent token of capital letters, digits and `-` with eight digits in a
/// row, other than the page's Order IDs, in the label part. Dates and phone numbers fall out by
/// those rules, a product's SKU by the label part.
pub fn guess_tracking_id(page: &PageText, order_ids: &[OrderId]) -> Option<String> {
    guess_id(page, |token| {
        order_ids.iter().any(|id| id.as_str() == token)
    })
}

/// The token most like an Order ID on a label page where none is found, for the owner to make a
/// form from or to type: shaped as a tracking ID's guess, other than the page's `tracking_id`.
pub fn guess_order_id(page: &PageText, tracking_id: Option<&TrackingId>) -> Option<String> {
    guess_id(page, |token| {
        tracking_id.is_some_and(|id| id.as_str() == token)
    })
}

fn guess_id(page: &PageText, except: impl Fn(&str) -> bool) -> Option<String> {
    let label = LabelPart::of(page);
    let mut counts: Vec<(String, usize)> = Vec::new();
    for raw in label.page.text.split_whitespace() {
        let token = raw.trim_matches(|c| TOKEN_TRIM.contains(c));
        let shaped = token
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
        let digits = token
            .split(|c: char| !c.is_ascii_digit())
            .any(|run| run.len() >= 8);
        if shaped && digits && !except(token) && label.prints(token) {
            bump(&mut counts, token);
        }
    }
    most_frequent(&counts).map(str::to_string)
}
