//! The label fields read from a page's text: the Order ID and the tracking ID.

use std::sync::OnceLock;

use regex::Regex;

use super::caption::{Caption, after_caption};
use crate::ids::{OrderId, TrackingId};

/// The characters trimmed from both ends of a tracking token.
pub(super) const TOKEN_TRIM: &str = " \t.,;:";

pub(crate) fn whitespace_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"\s+").expect("built-in whitespace regex"))
}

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

/// An Order ID form read only right after its caption.
pub struct Captioned<'a> {
    pub caption: &'a Caption,
    pub form: Form<'a>,
}

/// The Order ID on a page, or `None`: a token one of `forms` fits, anywhere on the page, each form
/// in turn, so a form the owner adds comes after those already there; else the ID right after one
/// of the `captioned` captions.
pub fn find_order_id(
    text: &str,
    forms: &[Form<'_>],
    captioned: &[Captioned<'_>],
) -> Option<OrderId> {
    (forms.iter())
        .find_map(|form| find_form_token(text, None, std::slice::from_ref(form)))
        .or_else(|| {
            captioned
                .iter()
                .find_map(|by| after_caption(text, by.caption, std::slice::from_ref(&by.form)))
        })
        .map(|id| OrderId::new(&id))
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

/// One tracking-ID form: its pattern as written, matched fully against a token and unanchored
/// against the whitespace-collapsed text.
pub struct Form<'a> {
    pub source: &'a str,
    pub full: &'a Regex,
    pub unanchored: &'a Regex,
}

/// The most frequent token of the text that one of `forms` matches fully, `None` when none does.
/// The owner's file decides which forms name a courier, so a form added there is read without a
/// program change.
pub fn find_tracking_id(text: &str, order_id: &OrderId, forms: &[Form<'_>]) -> Option<TrackingId> {
    find_form_token(text, Some(order_id.as_str()), forms).map(|token| TrackingId::new(&token))
}

/// The most frequent token of the text, other than `except`, that one of `forms` matches fully;
/// else the most frequent match in the whitespace-collapsed text.
fn find_form_token(text: &str, except: Option<&str>, forms: &[Form<'_>]) -> Option<String> {
    if forms.is_empty() {
        return None;
    }
    let mut counts: Vec<(String, usize)> = Vec::new();
    for raw in text.split_whitespace() {
        let token = raw.trim_matches(|c| TOKEN_TRIM.contains(c));
        if token.is_empty() || Some(token) == except {
            continue;
        }
        if forms.iter().any(|form| form.full.is_match(token)) {
            bump(&mut counts, token);
        }
    }
    if counts.is_empty() {
        // Spaced-out IDX/Tokopedia pages: the tracking ID is only whole in the collapsed text.
        let collapsed = whitespace_re().replace_all(text, "");
        for form in forms {
            let (pattern, re) = (form.source, form.unanchored);
            let left_boundary = pattern.starts_with(|c: char| c.is_ascii_digit());
            for m in re.find_iter(&collapsed) {
                if left_boundary && has_digit_left(&collapsed, m.start()) {
                    continue;
                }
                if has_digit_right(&collapsed, m.end()) {
                    continue;
                }
                if Some(m.as_str()) != except {
                    bump(&mut counts, m.as_str());
                }
            }
        }
    }
    most_frequent(&counts).map(str::to_string)
}

/// The token most like a tracking ID on a page whose courier no form names, for the owner to make
/// a form from: the most frequent token of capital letters, digits and `-` with eight digits in a
/// row, other than the page's Order ID. Dates, phone numbers and SKUs fall out by those rules.
pub fn guess_tracking_id(text: &str, order_id: Option<&OrderId>) -> Option<String> {
    guess_id(text, order_id.map(OrderId::as_str))
}

/// The token most like an Order ID on a label page where none is found, for the owner to make a
/// form from or to type: shaped as a tracking ID's guess, other than the page's `tracking_id`.
pub fn guess_order_id(text: &str, tracking_id: Option<&TrackingId>) -> Option<String> {
    guess_id(text, tracking_id.map(TrackingId::as_str))
}

fn guess_id(text: &str, except: Option<&str>) -> Option<String> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for raw in text.split_whitespace() {
        let token = raw.trim_matches(|c| TOKEN_TRIM.contains(c));
        let shaped = token
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-');
        let digits = token
            .split(|c: char| !c.is_ascii_digit())
            .any(|run| run.len() >= 8);
        if shaped && digits && Some(token) != except {
            bump(&mut counts, token);
        }
    }
    most_frequent(&counts).map(str::to_string)
}
