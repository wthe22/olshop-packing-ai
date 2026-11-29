//! What the Day screen says about a date its files do not let this copy write (ui/messages.md,
//! *Opening*): a date still keeping its journal, a newer format, or damage.

use packing_store::Damage;

/// One line for a date whose files cannot be written; none for a sound date.
pub(super) fn date_problem(damage: Option<&Damage>, journal: bool) -> Option<String> {
    let damage = damage?;
    Some(match journal {
        true => {
            "This date is still in the format of v0.8.0-beta.4 and older: close Packing and run \
                 tools/migrate-journal.py convert on the data folder. Nothing of it is shown."
                .to_string()
        }
        false => format!(
            "A file of this date cannot be read as written: {damage}. The date can be viewed; \
             nothing is written to it."
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_journal_names_the_script_and_damage_names_its_file() {
        let damage = |file, line| Damage {
            file,
            line,
            reason: "it was changed outside the program".to_string(),
        };
        let journal = date_problem(Some(&damage("journal.jsonl", None)), true).unwrap();
        assert!(
            journal.contains("run tools/migrate-journal.py convert"),
            "{journal}"
        );
        let day = date_problem(Some(&damage("day.toml", None)), false).unwrap();
        assert!(
            day.contains(
                "cannot be read as written: day.toml: it was changed outside the program."
            ),
            "{day}"
        );
        let csv = date_problem(Some(&damage("orders.csv", Some(3))), false).unwrap();
        assert!(csv.contains("orders.csv, line 3: "), "{csv}");
        assert_eq!(date_problem(None, false), None);
    }
}
