//! `order-contents.toml`: each `OrderContentID` a live batch names, with its items, and the next
//! free ID.

use packing_engine::record::{ORDER_CONTENTS_SCHEMA, OrderContent};
use serde::{Deserialize, Serialize};

use super::numbered::Numbered;

#[derive(Serialize, Deserialize)]
pub(super) struct Root {
    pub schema: String,
    pub auto_increment: u16,
    #[serde(default)]
    pub order_content: Numbered<OrderContent>,
}

/// The next free ID an `order-contents.toml` names, when the rest of it is not read.
pub(crate) fn auto_increment_of(text: &str) -> Option<u16> {
    #[derive(Deserialize)]
    struct Next {
        auto_increment: u16,
    }
    toml::from_str::<Next>(text)
        .ok()
        .map(|next| next.auto_increment)
}

pub(super) fn text(contents: Vec<(u16, OrderContent)>, auto_increment: u16) -> String {
    let root = Root {
        schema: ORDER_CONTENTS_SCHEMA.to_string(),
        auto_increment,
        order_content: Numbered(contents),
    };
    toml::to_string(&root).expect("plain TOML")
}
