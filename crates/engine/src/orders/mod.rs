//! A batch's pages as they are read, and a variation as it is shown. What a read reports besides
//! the copies is in the module beside this file.

use crate::text::PageText;

mod report;

pub use self::report::{LogoAnswer, UnseenLogo};

/// The slip's placeholder for a product without variants.
const DEFAULT_VARIATION: &str = "Default";

/// A variation as a summary shows it: empty for none, and for `Default`.
pub fn shown_variation(variation: &str) -> &str {
    match variation.trim() {
        DEFAULT_VARIATION => "",
        variant => variant,
    }
}

/// One page of a batch: the file index (in download order), the 0-based page index inside that
/// file, and the page text.
pub type PageItem = (usize, usize, PageText);
