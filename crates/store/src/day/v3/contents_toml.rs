//! `order-contents.toml` before 4.0: each `OrderContentID` a live batch names, with its items.

use packing_engine::record::OrderContent;
use serde::Deserialize;

use super::super::numbered::Numbered;

#[derive(Deserialize)]
pub(super) struct Root {
    #[serde(default)]
    pub order_content: Numbered<OrderContent>,
}
