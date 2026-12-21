//! Reminders (ui/reminders.md): the Order IDs the owner waits for, whose label is not printed or not
//! made yet, each with its notes and the date that prints it once one does. A reminder is for the dates
//! from the one it was made on until 7 days after.

use std::fmt;

use jiff::ToSpan;
use jiff::civil::Date;

use crate::ids::OrderId;
use crate::record::Datetime;

/// The days after the one a reminder was made on that its order is still looked for.
const DAYS_AFTER: i32 = 7;

/// One reminder. Only the owner deletes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reminder {
    pub order_id: OrderId,
    /// When it was made; none: by 0.11.0-alpha.10, which kept none.
    pub create_time: Option<Datetime>,
    /// One line of text; may be empty.
    pub notes: String,
    /// The date whose live batches print the order, when it was last looked for; none: not found.
    pub found_date: Option<Date>,
}

impl Reminder {
    /// Whether its order is looked for on `date`: from the date it was made on until 7 days after.
    /// One that does not say when it was made is for every date.
    pub fn is_for(&self, date: Date) -> bool {
        self.create_time.as_ref().is_none_or(|made| {
            let made = made.zoned().date();
            made <= date && date <= made.saturating_add(DAYS_AFTER.days())
        })
    }
}

/// Why a change of the reminders is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReminderError {
    NoOrderId,
    /// Another reminder has the Order ID.
    Listed(OrderId),
    /// No reminder has it any more: another copy of the app deleted it, or gave it another.
    NotListed(OrderId),
}

impl fmt::Display for ReminderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReminderError::NoOrderId => f.write_str("A reminder needs an Order ID."),
            ReminderError::Listed(id) => write!(f, "{id} is already in the list."),
            ReminderError::NotListed(id) => write!(f, "{id} is no longer in the list."),
        }
    }
}

/// Notes on one line: a line break becomes a space, and the ends are trimmed.
fn one_line(notes: &str) -> String {
    let lines: Vec<&str> = notes.split(['\r', '\n']).map(str::trim).collect();
    let kept: Vec<&str> = lines.into_iter().filter(|line| !line.is_empty()).collect();
    kept.join(" ")
}

fn typed(order_id: &str) -> Result<OrderId, ReminderError> {
    match order_id.trim() {
        "" => Err(ReminderError::NoOrderId),
        id => Ok(OrderId::new(id)),
    }
}

/// The place of the reminder with `id`.
fn place(reminders: &[Reminder], id: &OrderId) -> Option<usize> {
    reminders.iter().position(|one| one.order_id.same_as(id))
}

/// **Add**: a reminder made at `now`, not found until its order is looked for.
pub fn add_reminder(
    reminders: &mut Vec<Reminder>,
    order_id: &str,
    notes: &str,
    now: Datetime,
) -> Result<(), ReminderError> {
    let order_id = typed(order_id)?;
    if let Some(at) = place(reminders, &order_id) {
        return Err(ReminderError::Listed(reminders[at].order_id.clone()));
    }
    reminders.push(Reminder {
        order_id,
        create_time: Some(now),
        notes: one_line(notes),
        found_date: None,
    });
    Ok(())
}

/// **Edit** of the reminder `was`: another Order ID is not found until it is looked for. When it was
/// made stays.
pub fn edit_reminder(
    reminders: &mut [Reminder],
    was: &OrderId,
    order_id: &str,
    notes: &str,
) -> Result<(), ReminderError> {
    let order_id = typed(order_id)?;
    let at = place(reminders, was).ok_or_else(|| ReminderError::NotListed(was.clone()))?;
    if place(reminders, &order_id).is_some_and(|other| other != at) {
        return Err(ReminderError::Listed(order_id));
    }
    let one = &mut reminders[at];
    if !one.order_id.same_as(&order_id) {
        one.found_date = None;
    }
    one.order_id = order_id;
    one.notes = one_line(notes);
    Ok(())
}

/// **×**: a reminder another copy of the app deleted already is gone all the same.
pub fn delete_reminder(reminders: &mut Vec<Reminder>, order_id: &OrderId) {
    reminders.retain(|one| !one.order_id.same_as(order_id));
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    const ID: &str = "580000000000000001";

    fn made() -> Datetime {
        Datetime::parse("2026-10-07T23:50:00+07:00").unwrap()
    }

    #[test]
    fn a_reminder_is_for_the_date_it_was_made_on_and_the_7_after() {
        let mut list = Vec::new();
        add_reminder(&mut list, ID, "", made()).unwrap();
        let on = |month, day| list[0].is_for(date(2026, month, day));
        assert!(!on(10, 6), "saved before it was made");
        assert!(on(10, 7) && on(10, 14));
        assert!(!on(10, 15));
        let older = Reminder {
            create_time: None,
            ..list[0].clone()
        };
        assert!(older.is_for(date(2026, 1, 1)) && older.is_for(date(2027, 1, 1)));
    }

    #[test]
    fn a_reminder_is_added_edited_and_deleted_by_its_order_id() {
        let mut list = Vec::new();
        add_reminder(
            &mut list,
            &format!(" {ID} "),
            "Black, not pink.\r\n\r\n Check. ",
            made(),
        )
        .unwrap();
        assert_eq!(list[0].order_id, OrderId::new(ID));
        assert_eq!(list[0].notes, "Black, not pink. Check.");
        add_reminder(&mut list, "jy0000001234", "", made()).unwrap();
        let again = add_reminder(&mut list, "JY0000001234 ", "x", made()).unwrap_err();
        assert_eq!(again.to_string(), "jy0000001234 is already in the list.");
        assert_eq!(
            add_reminder(&mut list, "  ", "x", made()),
            Err(ReminderError::NoOrderId)
        );

        let (first, second) = (OrderId::new(ID), OrderId::new("JY0000001234"));
        list[0].found_date = Some(date(2026, 10, 7));
        list[1].found_date = Some(date(2026, 10, 7));
        edit_reminder(&mut list, &first, ID, "Pink after all.").unwrap();
        assert_eq!(
            list[0].found_date,
            Some(date(2026, 10, 7)),
            "the same order"
        );
        edit_reminder(&mut list, &second, "JY0000009999", "").unwrap();
        assert_eq!(list[1].found_date, None, "another order is looked for");
        assert_eq!(list[1].create_time, Some(made()), "it stays as made");
        assert_eq!(
            edit_reminder(&mut list, &first, "jy0000009999", ""),
            Err(ReminderError::Listed(OrderId::new("jy0000009999")))
        );
        let gone = edit_reminder(&mut list, &second, "JY0000005555", "").unwrap_err();
        assert_eq!(gone.to_string(), "JY0000001234 is no longer in the list.");

        delete_reminder(&mut list, &first);
        delete_reminder(&mut list, &first);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].order_id, OrderId::new("JY0000009999"));
    }
}
