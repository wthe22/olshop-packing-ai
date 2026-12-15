//! The parts of `parser.toml` this version reads that an owner's file from before v0.10.0-alpha.13
//! does not hold: the owner adds them by hand, and **Read labels** stops until then,
//! naming the lines to add.

use serde::Deserialize;
use toml::Spanned;

use super::PARSER_FILE;
use super::load::File;

/// What the owner's `parser.toml` still needs before labels are read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParserGap {
    /// The line of a key no longer read; 0 for parts that are missing.
    pub line: usize,
    pub reason: String,
    /// The lines to write.
    pub add: String,
}

/// The instant labels' courier and classifiers, which replace the `instant_tags` of old.
pub const INSTANT_PART: &str = r#"[[couriers]]
code = "instant"
name = "Instant"

[[courier_classifier]]
courier_code = "gojek"
tracking_caption = "Kode Pengambilan"
tracking_id = '[A-Z]{2}\d{4}|\d{2}[A-Z]{2}'
text = ["GKS"]

[[courier_classifier]]
courier_code = "instant"
tracking_caption = "Kode Pengambilan"
tracking_id = '[A-Z]{2}\d{4}|\d{2}[A-Z]{2}'"#;

const ORDER_ID_PART: &str = r#"[order_id]
forms = ['5\d{17}']
captioned = [
  { caption = "Order ID", form = '\d{18}' },
  { caption = "No. Pesanan", form = '\d{6}[0-9A-Z]{8}' },
]"#;

const SHIP_BY_PART: &str = r#"[ship_by]
captions = ["In transit by", "Batas Kirim"]"#;

const PACKING_LIST_PART: &str = r#"[packing_list]
text = ["Packing List"]"#;

#[derive(Deserialize)]
struct GapFile {
    #[serde(default)]
    courier_classifier: Vec<GapClassifier>,
    order_id: Option<toml::Table>,
    ship_by: Option<toml::Table>,
    packing_list: Option<toml::Table>,
}

#[derive(Deserialize)]
struct GapClassifier {
    instant_tags: Option<Spanned<toml::Value>>,
}

/// The first thing `parser.toml` still needs: the old `instant_tags` replaced, then every missing
/// table at once. `None` when nothing is missing or the file does not parse (its load names that).
pub fn parser_gap(text: &str) -> Option<ParserGap> {
    let found: GapFile = toml::from_str(text).ok()?;
    let old = found
        .courier_classifier
        .iter()
        .find_map(|classifier| classifier.instant_tags.as_ref());
    if let Some(old) = old {
        let file = File {
            name: PARSER_FILE,
            text,
        };
        return Some(ParserGap {
            line: file.error_at(old.span().start, String::new()).line,
            reason: "instant_tags is no longer read. Delete the gojek and grab classifiers, then \
                     add these lines."
                .to_string(),
            add: INSTANT_PART.to_string(),
        });
    }
    let has = |table: &Option<toml::Table>, key: &str| {
        table.as_ref().is_some_and(|table| table.contains_key(key))
    };
    let missing: Vec<(&str, &str)> = [
        (
            has(&found.order_id, "captioned"),
            "[order_id]",
            ORDER_ID_PART,
        ),
        (has(&found.ship_by, "captions"), "[ship_by]", SHIP_BY_PART),
        (
            has(&found.packing_list, "text"),
            "[packing_list]",
            PACKING_LIST_PART,
        ),
    ]
    .into_iter()
    .filter(|(held, ..)| !held)
    .map(|(_, name, part)| (name, part))
    .collect();
    if missing.is_empty() {
        return None;
    }
    let names: Vec<&str> = missing.iter().map(|(name, _)| *name).collect();
    let parts: Vec<&str> = missing.iter().map(|(_, part)| *part).collect();
    // An [order_id] with only the owner's own forms, which the Order ID question writes.
    let own = if found.order_id.is_some() && names.contains(&"[order_id]") {
        " Move your own Order ID forms into the new [order_id], after the first, and delete the old one."
    } else {
        ""
    };
    Some(ParserGap {
        line: 0,
        reason: format!(
            "{} missing. Add these lines at the end.{own}",
            names.join(", ")
        ),
        add: parts.join("\n\n"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflows::BUNDLED_PARSER;

    #[test]
    fn the_bundled_parser_needs_nothing_and_holds_every_part_as_written() {
        assert_eq!(parser_gap(BUNDLED_PARSER), None);
        for part in [INSTANT_PART, ORDER_ID_PART, SHIP_BY_PART, PACKING_LIST_PART] {
            for line in part.lines() {
                assert!(BUNDLED_PARSER.contains(line), "{line}");
            }
        }
    }

    #[test]
    fn old_instant_tags_are_named_at_their_line() {
        let text = "schema = \"1.0\"\n[[courier_classifier]]\ncourier_code = \"gojek\"\ninstant_tags = [\"GKS\"]\n";
        let gap = parser_gap(text).expect("a gap");
        assert_eq!(gap.line, 4);
        assert_eq!(gap.add, INSTANT_PART);
    }

    #[test]
    fn every_missing_table_is_named_at_once() {
        let text = "schema = \"1.0\"\n[order_id]\nforms = ['5\\d{17}']\n[packing_list]\ntext = [\"Packing List\"]\n";
        let gap = parser_gap(text).expect("a gap");
        assert_eq!(gap.line, 0);
        assert_eq!(
            gap.reason,
            "[order_id], [ship_by] missing. Add these lines at the end. Move your own Order ID \
             forms into the new [order_id], after the first, and delete the old one."
        );
        assert_eq!(gap.add, format!("{ORDER_ID_PART}\n\n{SHIP_BY_PART}"));
        let none_yet = parser_gap("schema = \"1.0\"\n").expect("a gap");
        assert_eq!(
            none_yet.reason,
            "[order_id], [ship_by], [packing_list] missing. Add these lines at the end."
        );
        assert_eq!(parser_gap("not toml ["), None);
    }
}
