//! A new batch and the date it is for: the one on screen, whatever date Search or Reminders opened since.

use super::*;

/// A date Search's **Open** reads in between.
const OTHER: &str = "2026-10-01";

#[test]
fn a_file_is_looked_up_in_the_date_on_screen() {
    let Some((_program, state, _guard)) = started("app-other-date") else {
        return skipped();
    };
    read(&state);
    save(&state);
    overview(&state, OTHER).unwrap();
    let files = checked(&state, date(), &inputs(), None).unwrap();
    assert_eq!(files[0].used_in_batch, Some(BatchId::new(1)));
}
