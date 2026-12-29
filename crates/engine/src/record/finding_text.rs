//! The words of a finding a saved batch keeps, made from its kind and the order it names: at the
//! read, and again when a date's `problems.toml` is read, so the date's files hold its parts only.

use crate::ids::OrderId;

/// What a finding's words name.
pub struct Named<'a> {
    /// The order's tracking ID, or its Order ID when it has none.
    pub label: &'a str,
    pub order_id: &'a OrderId,
    /// The page a page's finding is about.
    pub page: Option<u16>,
    /// The slip's printed total and the sum of its lines.
    pub totals: Option<(i64, i64)>,
}

pub fn finding_text(kind: &str, named: &Named<'_>) -> String {
    let label = named.label;
    match kind {
        "qty_total_differs" => {
            let (printed, sum) = named.totals.unwrap_or_default();
            format!(
                "Packing list total differs for {label}: printed {printed}, its lines add up to \
                 {sum}. Check that order when packing."
            )
        }
        "unknown_logo" => format!("Unknown logo on the label of {label}."),
        "unknown_courier" => format!(
            "Courier unknown for {label}. It is sorted normally; only a filter on courier cannot \
             see it."
        ),
        "courier_conflict" => format!("The courier clues of {label} name different couriers."),
        "no_order_id" => format!("No Order ID read for {label}."),
        "no_tracking_id" => format!(
            "No tracking ID read for order {}. Its label is saved as usual; only a filter on \
             tracking_id cannot see it.",
            named.order_id
        ),
        "no_packing_slip" => format!("No packing list for {label}: its items are not known."),
        "slip_next_page" => format!("The packing list of {label} is on the page after its label."),
        "no_area" => format!("No area read for {label}."),
        "no_ship_by" => {
            format!("No ship-by date read for {label}: see Parse rules, Ship by.")
        }
        "unknown_page" => format!(
            "Page {} is no label and is kept with {label}. If it is the shop's packing list, add its \
             heading in Parse rules, Packing list, to leave it out.",
            named.page.unwrap_or_default()
        ),
        "packing_list" => format!("{label}: the page reads as a packing list now."),
        "not_a_label" => format!("{label}: the page reads as no label now."),
        "other_order" => format!("{label}: the page reads as another order now."),
        "missing" => format!("{label}: a page the record writes is not there."),
        "doubled" => format!("{label}: a page is there more than once."),
        "order_id_twice" => format!("{label}: an Order ID is saved twice."),
        "no_input" => format!("{label}: the input is missing or not as saved."),
        "split_over_files" => {
            format!("{label}: a page is in another group PDF than the record puts it.")
        }
        "other_order_of_pages" => {
            format!("{label}: every page is there, but not in the printing order.")
        }
        other => format!("{label}: {}.", other.replace('_', " ")),
    }
}
