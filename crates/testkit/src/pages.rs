//! Label pages built from made-up text runs, as the PDF reader gives them: a label with its slip, the
//! slip's next page, the shop's packing list, and the pages of several input PDFs in read order.

use packing_engine::orders::PageItem;
use packing_engine::text::{LogoImage, PageText, Run};

/// A run of text at `x`, `y`, as wide as five points a character.
pub fn run(x: f64, y: f64, text: &str) -> Run {
    Run {
        x,
        y,
        right: x + 5.0 * text.chars().count() as f64,
        text: text.to_string(),
    }
}

/// A page from its runs: the text is the runs top to bottom, one per line.
pub fn page(runs: Vec<Run>, logos: &[(&str, Option<&str>)]) -> PageText {
    PageText {
        text: runs
            .iter()
            .map(|r| r.text.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        runs,
        width: 298.0,
        height: 420.0,
        logos: logos
            .iter()
            .map(|(hash, appearance)| LogoImage {
                hash: hash.to_string(),
                appearance: appearance.map(str::to_string),
            })
            .collect(),
    }
}

/// The slip table's header and one row of `quantity`; `total` printed under it.
pub fn slip(name: &str, quantity: i64, total: Option<i64>) -> Vec<Run> {
    let mut runs = vec![
        run(5.8, 130.0, "Product Name"),
        run(129.6, 130.0, "SKU"),
        run(172.2, 130.0, "Seller SKU"),
        run(264.6, 130.0, "Qty"),
        run(5.8, 122.0, name),
        run(129.6, 122.0, "honda"),
        run(172.2, 122.0, "SELL-01"),
        run(268.6, 122.0, &quantity.to_string()),
    ];
    if let Some(total) = total {
        runs.push(run(240.0, 106.0, "Qty Total:"));
        runs.push(run(288.3, 106.0, &total.to_string()));
    }
    runs
}

/// A label page: the Order ID, a tracking ID (when given), the deadline and a slip.
pub fn label(order: &str, tracking: Option<&str>, extra: &[&str], slip_runs: Vec<Run>) -> Vec<Run> {
    let mut runs = vec![run(5.8, 400.0, &format!("58000000000000000{order}"))];
    if let Some(tracking) = tracking {
        runs.push(run(5.8, 380.0, tracking));
    }
    runs.push(run(5.8, 370.0, "In transit by: 07/10/2026 23:59"));
    for (index, text) in extra.iter().enumerate() {
        runs.push(run(5.8, 360.0 - index as f64 * 10.0, text));
    }
    runs.extend(slip_runs);
    runs
}

/// A continuation page: the slip's header, the Order ID and a row.
pub fn continuation(order: &str, name: &str, quantity: i64, total: Option<i64>) -> Vec<Run> {
    let mut runs = slip(name, quantity, total);
    runs.push(run(
        150.0,
        98.0,
        &format!("Order ID: 58000000000000000{order}"),
    ));
    runs
}

/// A packing list: the shop's page, headed `Packing List`, with no tracking ID and no courier.
pub fn packing_list(order: &str, name: &str) -> Vec<Run> {
    let mut runs = continuation(order, name, 1, None);
    runs.push(run(5.8, 140.0, "Packing List"));
    runs
}

pub fn pages(inputs: Vec<Vec<PageText>>) -> Vec<PageItem> {
    inputs
        .into_iter()
        .enumerate()
        .flat_map(|(input, pages)| {
            pages
                .into_iter()
                .enumerate()
                .map(move |(index, page)| (input, index, page))
        })
        .collect()
}
