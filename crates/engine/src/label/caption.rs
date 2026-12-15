//! What a label prints right after a caption `parser.toml` names (parser.md): an ID a form fits,
//! or the ship-by date. A caption is found whatever its spacing and case, so a spaced-out page,
//! which prints one letter per run, finds it too.

use std::sync::OnceLock;

use jiff::civil::Date;
use regex::Regex;

use super::fields::{Form, TOKEN_TRIM, whitespace_re};
use crate::text::PageText;

/// How far from the caption's line an ID printed beside it in large type may sit, in points.
const BESIDE_REACH: f64 = 30.0;

/// A caption as `parser.toml` writes it, and how it is found.
#[derive(Clone, Debug)]
pub struct Caption {
    pub words: String,
    /// Its letters with any whitespace between them, in any case, then a separator: spaces, a
    /// colon (also the fullwidth one) or the `-` of an empty box.
    found: Regex,
    /// Its letters in lower case, for a run's whitespace-collapsed text.
    letters: String,
}

impl Caption {
    pub fn new(words: &str) -> Self {
        let letters: Vec<char> = words.chars().filter(|c| !c.is_whitespace()).collect();
        let escaped: Vec<String> = letters
            .iter()
            .map(|c| regex::escape(&c.to_string()))
            .collect();
        let pattern = format!("(?i){}[\\s:\u{FF1A}-]*", escaped.join("\\s*"));
        Self {
            words: words.to_string(),
            found: Regex::new(&pattern).expect("escaped letters make a regex"),
            letters: letters.iter().collect::<String>().to_lowercase(),
        }
    }

    /// Where the text after each place `text` prints the caption starts.
    fn ends<'t>(&'t self, text: &'t str) -> impl Iterator<Item = usize> + 't {
        self.found.find_iter(text).map(|found| found.end())
    }

    /// Whether a run's text holds the caption.
    fn in_run(&self, text: &str) -> bool {
        whitespace_re()
            .replace_all(text, "")
            .to_lowercase()
            .contains(&self.letters)
    }
}

/// The ID one of `forms` fits right after the caption in the page's text; on a spaced-out page the
/// letters of several tokens joined, ending where a token ends, so a longer token is never cut.
pub fn after_caption(text: &str, caption: &Caption, forms: &[Form<'_>]) -> Option<String> {
    caption.ends(text).find_map(|at| id_at(&text[at..], forms))
}

fn id_at(rest: &str, forms: &[Form<'_>]) -> Option<String> {
    let token = rest
        .split_whitespace()
        .next()?
        .trim_matches(|c| TOKEN_TRIM.contains(c));
    if forms.iter().any(|form| form.full.is_match(token)) {
        return Some(token.to_string());
    }
    let collapsed = whitespace_re().replace_all(rest, "");
    forms.iter().find_map(|form| {
        let found = form
            .unanchored
            .find(&collapsed)
            .filter(|m| m.start() == 0)?;
        ends_a_token(rest, found.end()).then(|| found.as_str().to_string())
    })
}

/// Whether the first `len` bytes of `rest`'s letters, whitespace left out, end where a token ends.
fn ends_a_token(rest: &str, len: usize) -> bool {
    let mut seen = 0;
    let mut after = rest.chars().skip_while(|c| {
        if seen >= len {
            return false;
        }
        if !c.is_whitespace() {
            seen += c.len_utf8();
        }
        true
    });
    after
        .next()
        .is_none_or(|c| c.is_whitespace() || TOKEN_TRIM.contains(c))
}

/// The ID one of `forms` fits after the caption: in the text, else a run of its own on the
/// caption's line, where an instant label prints its pickup code beside the caption in large type.
pub fn read_after_caption(
    page: &PageText,
    caption: &Caption,
    forms: &[Form<'_>],
) -> Option<String> {
    if let Some(id) = after_caption(&page.text, caption, forms) {
        return Some(id);
    }
    let line = page.runs.iter().find(|run| caption.in_run(&run.text))?;
    page.runs
        .iter()
        .filter(|run| (run.y - line.y).abs() <= BESIDE_REACH)
        .map(|run| run.text.trim())
        .find(|text| forms.iter().any(|form| form.full.is_match(text)))
        .map(str::to_string)
}

fn date_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^(\d{2})[/-](\d{2})[/-](\d{4})").expect("built-in date regex"))
}

/// The date printed right after one of the ship-by captions, as dd/mm/yyyy or dd-mm-yyyy: in the
/// text, then in the whitespace-collapsed text of a spaced-out page. `None` when absent.
pub fn find_ship_by(text: &str, captions: &[Caption]) -> Option<Date> {
    let collapsed = whitespace_re().replace_all(text, "");
    captions
        .iter()
        .find_map(|caption| date_after(text, caption).or_else(|| date_after(&collapsed, caption)))
}

fn date_after(text: &str, caption: &Caption) -> Option<Date> {
    caption.ends(text).find_map(|at| {
        let caps = date_re().captures(&text[at..])?;
        let part = |i: usize| caps[i].parse::<i16>().ok();
        let (day, month) = (i8::try_from(part(1)?).ok()?, i8::try_from(part(2)?).ok()?);
        Date::new(part(3)?, month, day).ok()
    })
}
