//! The sort rules a date kept, read in the words of today whichever syntax its file was written in.

use packing_engine::label_order::LabelOrder;
use packing_engine::rules::{convert_filter, convert_sort_key};
use serde::de::{Deserialize, Deserializer, Error};

/// A filter of a date before 4.1 in the words of today. One that was no filter then is kept as its
/// text: it fails when it is run, as it did.
pub(super) fn filter_now(filter: &str) -> String {
    convert_filter(filter).unwrap_or_else(|_| filter.to_string())
}

/// A label order whose keys may have their names of before 4.1.
pub(super) fn order_by<'de, D: Deserializer<'de>>(deserializer: D) -> Result<LabelOrder, D::Error> {
    let keys = Vec::<String>::deserialize(deserializer)?;
    let now: Vec<String> = keys.iter().map(|key| convert_sort_key(key)).collect();
    LabelOrder::parse(&now).map_err(D::Error::custom)
}

/// [`order_by`] for a key that may be left out.
pub(super) fn own_order_by<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<LabelOrder>, D::Error> {
    order_by(deserializer).map(Some)
}
