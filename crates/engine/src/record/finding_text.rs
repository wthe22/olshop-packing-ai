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
                "Packing list total does not add up for {label}: printed {printed}, but the items \
                 add up to {sum}. Check that order when packing."
            )
        }
        "unknown_logo" => format!("Unknown logo on the label of {label}."),
        "unknown_courier" => format!(
            "Courier unknown for {label}. It is sorted as usual, but a filter on courier will not \
             find it."
        ),
        "courier_conflict" => format!("The courier clues of {label} name different couriers."),
        "no_order_id" => format!("No Order ID read for {label}."),
        "no_tracking_id" => format!(
            "No tracking ID read for order {}. Its label is saved as usual, but a filter on \
             tracking ID will not find it.",
            named.order_id
        ),
        "no_packing_slip" => format!("No packing list for {label}: its items are not known."),
        "slip_next_page" => format!("The packing list of {label} is on the page after its label."),
        "no_area" => format!("No delivery area read for {label}."),
        "no_ship_by" => {
            format!("No ship-by date read for {label}: see Parse rules, Ship by.")
        }
        "unknown_page" => format!(
            "Page {} is not a label and is kept with {label}. If it is the shop's packing list, add \
             its heading in Parse rules, Packing list, to leave it out.",
            named.page.unwrap_or_default()
        ),
        "packing_list" => format!("{label}: the page reads as a packing list now."),
        "not_a_label" => format!("{label}: the page no longer reads as a label."),
        "other_order" => format!("{label}: the page reads as another order now."),
        "missing" => format!("{label}: a page that was saved is missing."),
        "doubled" => format!("{label}: a page is there more than once."),
        "order_id_twice" => format!("{label}: an Order ID is saved twice."),
        "no_input" => format!("{label}: missing, or changed since it was saved."),
        "split_over_files" => {
            format!("{label}: it holds a page that was saved in another group PDF.")
        }
        "other_order_of_pages" => {
            format!("{label}: every page is there, but not in the printing order.")
        }
        other => format!("{label}: {}.", other.replace('_', " ")),
    }
}
