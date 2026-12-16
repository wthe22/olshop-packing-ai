//! What a read reports besides the copies: the unseen logos and instant tags with the owner's
//! answers.

use serde::Deserialize;

use crate::ids::OrderId;

/// A header-band image the courier data does not know. The logo prompt asks the owner about
/// each one once; the answer is remembered in `parser.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnseenLogo {
    /// XXH3-64 (16 hex) of the image's encoded bytes.
    pub hash: String,
    /// XXH3-64 (16 hex) of the image's appearance, when `packing-pdf` computed it.
    pub appearance: Option<String>,
    /// The pages carrying the image.
    pub pages: usize,
    /// The orders carrying it, in download order.
    pub order_ids: Vec<OrderId>,
}

impl UnseenLogo {
    /// The orders carrying the image.
    pub fn orders(&self) -> usize {
        self.order_ids.len()
    }
}

/// The owner's answer about one unseen logo (the logo prompt): the shape the window sends, tagged
/// by `kind`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LogoAnswer {
    /// The logo is one of the label profile of this name of this courier (its code).
    Profile { courier: String, name: String },
    /// The image is no courier's logo (a buying channel's strip).
    NotCourier,
    /// Say nothing about it; the orders stay unknown.
    Skip,
}
