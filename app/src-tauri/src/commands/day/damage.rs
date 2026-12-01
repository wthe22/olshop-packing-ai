//! What the Day screen says about a date its files do not let this copy write (ui/messages.md,
//! *Opening*): a newer format, or damage.

use packing_store::Damage;

/// One line for a date whose files cannot be written; none for a sound date.
pub(super) fn date_problem(damage: Option<&Damage>) -> Option<String> {
    damage.map(|damage| {
        format!(
            "A file of this date cannot be read as written: {damage}. The date can be viewed; \
             nothing is written to it."
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_names_its_file() {
        let damage = |file, line| Damage {
            file,
            line,
            reason: "it was changed outside the program".to_string(),
        };
        let day = date_problem(Some(&damage("day.toml", None))).unwrap();
        assert!(
            day.contains(
                "cannot be read as written: day.toml: it was changed outside the program."
            ),
            "{day}"
        );
        let csv = date_problem(Some(&damage("orders.csv", Some(3)))).unwrap();
        assert!(csv.contains("orders.csv, line 3: "), "{csv}");
        assert_eq!(date_problem(None), None);
    }
}
