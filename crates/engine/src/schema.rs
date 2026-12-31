//! Schema versions `X.Y` (data/README.md, *Types, versions and names*): a copy reads every file of
//! its own X and passes over what it does not know; a file of another X it does not read.

use std::fmt;

use serde::{Serialize, Serializer};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Schema {
    major: u16,
    minor: u16,
}

/// How a file's `schema` stands to the one this copy writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemaFit {
    /// The same X: read, whatever its Y.
    Reads,
    /// A lower X: read only by the owner's migration.
    Older,
    /// A higher X: a newer copy's, not read.
    Newer,
}

impl Schema {
    pub const fn new(major: u16, minor: u16) -> Self {
        Self { major, minor }
    }

    /// `X.Y`, each a whole number; anything else is none.
    pub fn parse(text: &str) -> Option<Self> {
        let (major, minor) = text.split_once('.')?;
        let number = |part: &str| {
            (!part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
                .then(|| part.parse().ok())
                .flatten()
        };
        Some(Self::new(number(major)?, number(minor)?))
    }

    /// How `found` stands to `self`, the version this copy writes.
    pub fn fit(self, found: Schema) -> SchemaFit {
        match found.major.cmp(&self.major) {
            std::cmp::Ordering::Equal => SchemaFit::Reads,
            std::cmp::Ordering::Less => SchemaFit::Older,
            std::cmp::Ordering::Greater => SchemaFit::Newer,
        }
    }

    /// Whether `found` is of this copy's X but a lower Y: read as it is, and brought to this Y by
    /// the owner's migration.
    pub fn is_behind(self, found: Schema) -> bool {
        found.major == self.major && found.minor < self.minor
    }

    /// Whether `found` is of this copy's X but a higher Y: it reads, and may hold what this copy passes
    /// over, so this copy never writes it again.
    pub fn is_ahead(self, found: Schema) -> bool {
        found.major == self.major && found.minor > self.minor
    }

    /// Every lower Y of this X, oldest first: `3.0` of `3.1`.
    pub fn behind(self) -> Vec<Schema> {
        (0..self.minor)
            .map(|minor| Self::new(self.major, minor))
            .collect()
    }

    /// `2.x`: every version this copy reads.
    pub fn family(self) -> String {
        format!("{}.x", self.major)
    }
}

impl fmt::Display for Schema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

impl Serialize for Schema {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_is_two_whole_numbers() {
        let cases = [
            ("2.0", Some(Schema::new(2, 0))),
            ("2.10", Some(Schema::new(2, 10))),
            ("10.1", Some(Schema::new(10, 1))),
            ("2", None),
            ("2.", None),
            (".1", None),
            ("2.1.0", None),
            ("v2.1", None),
            ("2.+1", None),
            ("", None),
        ];
        for (text, want) in cases {
            assert_eq!(Schema::parse(text), want, "{text:?}");
        }
    }

    #[test]
    fn a_copy_reads_every_version_of_its_major() {
        let ours = Schema::new(2, 1);
        let cases = [
            ("2.0", SchemaFit::Reads),
            ("2.1", SchemaFit::Reads),
            ("2.7", SchemaFit::Reads),
            ("1.9", SchemaFit::Older),
            ("3.0", SchemaFit::Newer),
        ];
        for (text, want) in cases {
            assert_eq!(ours.fit(Schema::parse(text).unwrap()), want, "{text}");
        }
        assert!(Schema::new(2, 2) > ours && Schema::new(10, 0) > Schema::new(9, 9));
    }

    #[test]
    fn only_a_lower_y_of_its_own_x_is_behind() {
        let ours = Schema::new(3, 1);
        let cases = [
            ("3.0", true),
            ("3.1", false),
            ("3.2", false),
            ("2.9", false),
            ("4.0", false),
        ];
        for (text, want) in cases {
            assert_eq!(ours.is_behind(Schema::parse(text).unwrap()), want, "{text}");
        }
        assert_eq!(ours.behind(), [Schema::new(3, 0)]);
        assert_eq!(
            Schema::new(2, 2).behind(),
            [Schema::new(2, 0), Schema::new(2, 1)]
        );
        assert_eq!(Schema::new(1, 0).behind(), []);
    }

    #[test]
    fn it_reads_and_writes_as_x_dot_y() {
        assert_eq!(Schema::new(2, 1).to_string(), "2.1");
        assert_eq!(Schema::new(2, 1).family(), "2.x");
        assert_eq!(
            serde_json::to_string(&Schema::new(1, 0)).unwrap(),
            "\"1.0\""
        );
    }
}
