//! What a label prints right after a caption `parser.toml` names (parser.md): an ID a form fits,
//! or the ship-by date. A caption is found whatever its spacing and case, so a spaced-out page,
//! which prints one letter per run, finds it too; what follows it counts only where the page's
//! label part prints it.

use jiff::civil::{Date, date};
use jiff::fmt::strtime::{self, BrokenDownTime};
use regex::Regex;

use super::fields::{Form, TOKEN_TRIM, has_digit_right, whitespace_re};
use super::part::LabelPart;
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
    /// The caption of `words`; one the program writes, whose regex always builds.
    pub fn new(words: &str) -> Self {
        Self::try_new(words).expect("a caption the program writes builds")
    }

    /// The caption of `words` from the owner's file: `None` when its regex is too large to build.
    pub fn try_new(words: &str) -> Option<Self> {
        let letters: Vec<char> = words.chars().filter(|c| !c.is_whitespace()).collect();
        let escaped: Vec<String> = letters
            .iter()
            .map(|c| regex::escape(&c.to_string()))
            .collect();
        let pattern = format!("(?i){}[\\s:\u{FF1A}-]*", escaped.join("\\s*"));
        Some(Self {
            words: words.to_string(),
            found: Regex::new(&pattern).ok()?,
            letters: letters.iter().collect::<String>().to_lowercase(),
        })
    }

    /// Whether `page` prints the caption anywhere, whatever follows it.
    pub fn on(&self, page: &PageText) -> bool {
        self.found.is_match(&page.text) || page.runs.iter().any(|run| self.in_run(&run.text))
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

/// The ID one of `forms` fits right after the caption in the page's text, where the label part
/// prints it; on a spaced-out page the letters of several tokens joined, ending where a token ends,
/// so a longer token is never cut.
pub(super) fn after_caption(
    label: &LabelPart,
    caption: &Caption,
    forms: &[Form<'_>],
) -> Option<String> {
    let text = &label.page.text;
    caption
        .ends(text)
        .find_map(|at| id_at(&text[at..], forms).filter(|id| label.prints(id)))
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

/// The ID one of `forms` fits after the caption, in the page's label part: in the text, else a run
/// of its own on the caption's line, where an instant label prints its pickup code beside the
/// caption in large type.
pub fn read_after_caption(
    page: &PageText,
    caption: &Caption,
    forms: &[Form<'_>],
) -> Option<String> {
    let label = LabelPart::of(page);
    if let Some(id) = after_caption(&label, caption, forms) {
        return Some(id);
    }
    let page = &label.page;
    let line = page.runs.iter().find(|run| caption.in_run(&run.text))?;
    page.runs
        .iter()
        .filter(|run| (run.y - line.y).abs() <= BESIDE_REACH)
        .map(|run| run.text.trim())
        .find(|text| forms.iter().any(|form| form.full.is_match(text)))
        .map(str::to_string)
}

/// A date's format as `strptime` writes it (`%d/%m/%Y`), read with no other parser. It is tried
/// on a known date and time when the file is read, so a format that cannot give a whole date back is
/// refused there, never met while labels are read.
#[derive(Clone, Debug)]
pub struct DateFormat {
    pub source: String,
}

impl DateFormat {
    /// The format, or `None` when writing a known date and time with it and reading it back does
    /// not give that day: an unknown directive, or no day, month or year.
    pub fn new(source: &str) -> Option<Self> {
        let known = date(2026, 12, 31).at(23, 59, 58, 0);
        let written = strtime::format(source, known).ok()?;
        let back = BrokenDownTime::parse(source, &written)
            .ok()?
            .to_date()
            .ok()?;
        (back == known.date()).then(|| Self {
            source: source.to_string(),
        })
    }

    /// The date this format reads at the start of `text`, and the length of text it took.
    fn read(&self, text: &str) -> Option<(Date, usize)> {
        let (time, len) = BrokenDownTime::parse_prefix(&self.source, text).ok()?;
        Some((time.to_date().ok()?, len))
    }
}

/// A ship-by caption and the format of the date printed right after it.
#[derive(Clone, Debug)]
pub struct ShipBy {
    pub caption: Caption,
    pub format: DateFormat,
    pub description: String,
}

/// How much of the text after a ship-by caption a spaced-out page's date is looked for in.
const DATE_REACH: usize = 80;

/// The date printed right after one of the ship-by captions, in its format, where the label part
/// prints it; the captions are tried in order. `None` when absent.
pub fn find_ship_by(page: &PageText, ship_by: &[ShipBy]) -> Option<Date> {
    let label = LabelPart::of(page);
    ship_by.iter().find_map(|by| date_after(&label, by))
}

/// The date after the caption: in the text, ending where no digit follows, as a format that takes two
/// digits of a four-digit year would read another year; else, on a spaced-out page, in the
/// whitespace-collapsed text, ending where a token ends.
fn date_after(label: &LabelPart, by: &ShipBy) -> Option<Date> {
    let text = &label.page.text;
    by.caption.ends(text).find_map(|at| {
        let rest = &text[at..];
        let (date, printed) = match by.format.read(rest) {
            Some((date, len)) if !has_digit_right(rest, len) => (date, rest[..len].to_string()),
            _ => {
                let head: String = rest.chars().take(DATE_REACH).collect();
                let collapsed = whitespace_re().replace_all(&head, "");
                let (date, len) = by.format.read(&collapsed)?;
                ends_a_token(rest, len).then_some(())?;
                (date, collapsed[..len].to_string())
            }
        };
        label.prints(&printed).then_some(date)
    })
}
