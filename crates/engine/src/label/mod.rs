//! The label fields a page is read for: the Order IDs, the tracking ID, the deadline, the sender
//! the receiver's area and the weight, each in the module beside this file.

mod area;
mod caption;
mod fields;
mod part;
mod sender;
mod weight;

pub use self::area::find_area;
pub use self::caption::{Caption, DateFormat, ShipBy, find_ship_by, read_after_caption};

pub use self::fields::{
    Form, OrderIdRule, find_order_id, find_order_ids, find_tracking_id, guess_order_id,
    guess_tracking_id,
};
pub use self::part::{LabelPart, Labelled};
pub use self::sender::{Sender, SenderText, find_sender};
pub use self::weight::find_weight;
