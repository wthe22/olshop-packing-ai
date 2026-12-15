//! The label fields a page is read for: the Order ID, the tracking ID, the deadline, the sender
//! the receiver's area and the weight, each in the module beside this file.

mod area;
mod caption;
mod fields;
mod sender;
mod weight;

pub use self::area::find_area;
pub use self::caption::{Caption, after_caption, find_ship_by, read_after_caption};

pub(crate) use self::fields::whitespace_re;
pub use self::fields::{
    Captioned, Form, find_order_id, find_tracking_id, guess_order_id, guess_tracking_id,
};
pub use self::sender::{Sender, SenderText, find_sender};
pub use self::weight::find_weight;
