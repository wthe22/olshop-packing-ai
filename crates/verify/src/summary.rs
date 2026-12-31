//! V6: a summary PDF saved on request, its printed counts read back as text, equal the date files':
//! the orders, units and groups of its header, the ledger of its facts page, and each group bar's
//! orders and units, in group order. An account's summary counts that account's orders and the whole
//! batch's ledger.

use std::path::Path;
use std::sync::OnceLock;

use lopdf::Document;
use regex::Regex;

use crate::ledger::account_of;
use crate::record::{Batch, Order, pages};
use crate::{About, BatchSummaryCheck, Findings, MISSING};

fn counts_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(\d+) orders?\D+(\d+) units?\D+(\d+) groups?").expect("built-in counts regex")
    })
}

/// A group bar's counts, `<orders> orders · <units> units` (`1 order`, `1 unit` since
/// 0.9.0-beta.2, `1 orders` before), looked for after the ledger: the group
/// pages follow the facts pages, whose account rows read the same. The page header's counts read
/// the same too and go on to `<groups> groups`, which tells the two apart. The group's name before them is not
/// read: lopdf reads no text of a character the summary draws with its CID font (an `é` in a name).
fn group_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(\d+) orders?\D+(\d+) units?(\D+\d+ groups?)?").expect("built-in group regex")
    })
}

fn ledger_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(\d+) pages read\D+(\d+) written\D+(\d+) left out")
            .expect("built-in ledger regex")
    })
}

/// A summary of `batch` saved on request: its header and group bars count the account's orders and
/// the groups that hold one (every order when of all accounts); its ledger is the whole batch's.
pub(crate) fn check_batch_summary(
    batch: &Batch,
    check: &BatchSummaryCheck<'_>,
    findings: &mut Findings,
) {
    let path = check.path;
    let file = path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().to_string());
    if !path.is_file() {
        findings.error(MISSING, About::Batch, format!("{file} was not written"));
        return;
    }
    let mut mine = batch.clone();
    if let Some(account) = check.account {
        mine.orders
            .retain(|order| account_of(order.shop.as_deref(), check.accounts) == account);
    }
    let orders = &mine.orders;
    mine.groups
        .retain(|group| orders.iter().any(|order| order.group == group.code));
    check_counts(&mine, batch, path, &file, findings);
}

/// `shown`'s orders, units, groups and group bars, and `whole`'s ledger, as `file` prints them.
fn check_counts(shown: &Batch, whole: &Batch, path: &Path, file: &str, findings: &mut Findings) {
    let text = Document::load(path).ok().and_then(|doc| {
        let pages: Vec<u32> = doc.get_pages().keys().copied().collect();
        doc.extract_text(&pages).ok()
    });
    let Some(text) = text else {
        findings.error(
            MISSING,
            About::Batch,
            format!("{file} cannot be read as text"),
        );
        return;
    };
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");

    let groups = &shown.groups;
    let read: u64 = whole
        .inputs
        .iter()
        .map(|input| input.page_count as u64)
        .sum();
    let written: u64 = whole
        .orders
        .iter()
        .map(|o| pages(o.page_start, o.page_end))
        .sum();
    let left: u64 = whole
        .left_out
        .iter()
        .map(|l| pages(l.page_start, l.page_end))
        .chain(
            whole
                .left_out_pages
                .iter()
                .map(|l| pages(l.page_start, l.page_end)),
        )
        .sum();

    let mut compare = |what: &str, re: &Regex, want: [u64; 3]| match re.captures(&text) {
        None => findings.error(MISSING, About::Batch, format!("{file} prints no {what}")),
        Some(caps) => {
            let printed: Vec<u64> = (1..=3)
                .map(|i| caps[i].parse().unwrap_or(u64::MAX))
                .collect();
            if printed != want {
                findings.error(
                    MISSING,
                    About::Batch,
                    format!("{file} prints the {what} {printed:?}, but {want:?} are saved"),
                );
            }
        }
    };
    let all: Vec<&Order> = shown.orders.iter().collect();
    compare(
        "orders, units and groups",
        counts_re(),
        [all.len() as u64, units(shown, &all), groups.len() as u64],
    );
    compare(
        "pages read, written and left out",
        ledger_re(),
        [read, written, left],
    );

    let after_ledger = ledger_re()
        .find(&text)
        .map_or(text.len(), |ledger| ledger.end());
    let printed: Vec<Option<[u64; 2]>> = group_re()
        .captures_iter(&text[after_ledger..])
        .filter(|caps| caps.get(3).is_none())
        .map(|caps| Some([caps[1].parse().ok()?, caps[2].parse().ok()?]))
        .collect();
    if printed.len() != groups.len() {
        findings.error(
            MISSING,
            About::Batch,
            format!(
                "{file} prints {} group bars, but the batch has {} group PDFs",
                printed.len(),
                groups.len()
            ),
        );
    }
    for (at, group) in groups.iter().enumerate() {
        let orders: Vec<&Order> = shown
            .orders
            .iter()
            .filter(|order| order.group == group.code)
            .collect();
        let want = [orders.len() as u64, units(shown, &orders)];
        let printed = printed.get(at).copied().flatten();
        if printed != Some(want) {
            findings.error(
                MISSING,
                About::Batch,
                format!(
                    "{file} prints the orders and units {printed:?} for {}, but {want:?} are saved",
                    group.file
                ),
            );
        }
    }
}

fn units(batch: &Batch, orders: &[&Order]) -> u64 {
    orders
        .iter()
        .filter_map(|order| batch.contents.get(&order.content))
        .flat_map(|content| &content.items)
        .map(|item| item.quantity as u64)
        .sum()
}
