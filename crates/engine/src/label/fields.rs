//! The label fields read from a page's text: the Order ID and the tracking ID.

use std::sync::OnceLock;

use regex::Regex;

use super::caption::{Caption, after_caption};
use super::part::LabelPart;
use crate::ids::{OrderId, TrackingId};
use crate::text::PageText;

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

/// How an Order ID is read: with no caption, a token its form fits anywhere on the label part; with
/// one, the ID right after the caption.
pub struct OrderIdRule<'a> {
    pub caption: Option<&'a Caption>,
    pub form: Form<'a>,
}

/// The Order ID on a page, or `None`: the first of `rules`, in order, that finds one in the page's
/// label part.
pub fn find_order_id(page: &PageText, rules: &[OrderIdRule<'_>]) -> Option<OrderId> {
    let label = LabelPart::of(page);
    (rules.iter())
        .find_map(|rule| {
            let form = std::slice::from_ref(&rule.form);
            match rule.caption {
                None => find_form_token(&label, None, form),
                Some(caption) => after_caption(&label, caption, form),
            }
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

/// One tracking-ID form, matched fully against a token and unanchored against the
/// whitespace-collapsed text.
pub struct Form<'a> {
    pub full: &'a Regex,
    pub unanchored: &'a Regex,
}

/// The most frequent token of the page's label part that one of `forms` matches fully, `None`
/// when none does. The owner's file decides which forms name a courier, so a form added there is
/// read without a program change.
pub fn find_tracking_id(
    page: &PageText,
    order_id: &OrderId,
    forms: &[Form<'_>],
) -> Option<TrackingId> {
    let label = LabelPart::of(page);
    find_form_token(&label, Some(order_id.as_str()), forms).map(|token| TrackingId::new(&token))
}

/// The most frequent token of the text the label part prints, other than `except`, that one of
/// `forms` matches fully; else the most frequent such match in the whitespace-collapsed text, never
/// one inside `except` there: a short form fits a piece of the Order ID.
fn find_form_token(label: &LabelPart, except: Option<&str>, forms: &[Form<'_>]) -> Option<String> {
    if forms.is_empty() {
        return None;
    }
    let text = &label.page.text;
    let mut counts: Vec<(String, usize)> = Vec::new();
    for raw in text.split_whitespace() {
        let token = raw.trim_matches(|c| TOKEN_TRIM.contains(c));
        if token.is_empty() || Some(token) == except || !label.prints(token) {
            continue;
        }
        if forms.iter().any(|form| form.full.is_match(token)) {
            bump(&mut counts, token);
        }
    }
    if counts.is_empty() {
        // Spaced-out IDX/Tokopedia pages: the tracking ID is only whole in the collapsed text.
        let collapsed = whitespace_re().replace_all(text, "");
        let inside_except = |start: usize, end: usize| {
            except.is_some_and(|id| {
                !id.is_empty()
                    && (collapsed.match_indices(id))
                        .any(|(at, _)| at <= start && end <= at + id.len())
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
                if Some(m.as_str()) != except && label.prints(m.as_str()) {
                    bump(&mut counts, m.as_str());
                }
            }
        }
    }
    most_frequent(&counts).map(str::to_string)
}

/// The token most like a tracking ID on a page whose courier no form names, for the owner to make
/// a form from: the most frequent token of capital letters, digits and `-` with eight digits in a
/// row, other than the page's Order ID, in the label part. Dates and phone numbers fall out by
/// those rules, a product's SKU by the label part.
pub fn guess_tracking_id(page: &PageText, order_id: Option<&OrderId>) -> Option<String> {
    guess_id(page, order_id.map(OrderId::as_str))
}

/// The token most like an Order ID on a label page where none is found, for the owner to make a
/// form from or to type: shaped as a tracking ID's guess, other than the page's `tracking_id`.
pub fn guess_order_id(page: &PageText, tracking_id: Option<&TrackingId>) -> Option<String> {
    guess_id(page, tracking_id.map(TrackingId::as_str))
}

fn guess_id(page: &PageText, except: Option<&str>) -> Option<String> {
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
        if shaped && digits && Some(token) != except && label.prints(token) {
            bump(&mut counts, token);
        }
    }
    most_frequent(&counts).map(str::to_string)
}
