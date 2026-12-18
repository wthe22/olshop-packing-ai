//! A TOML table keyed by number (`[input_pdfs.1]`), written in the numbers' order: a key is text,
//! and `10` would sort before `2`.

use std::collections::BTreeMap;

use serde::de::{Deserialize, Deserializer, Error};
use serde::ser::{Serialize, SerializeMap, Serializer};

#[derive(Clone, Debug, PartialEq)]
pub struct Numbered<T>(pub Vec<(u16, T)>);

impl<T> Default for Numbered<T> {
    fn default() -> Self {
        Numbered(Vec::new())
    }
}

impl<T> Numbered<T> {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, key: u16) -> Option<&T> {
        self.0
            .iter()
            .find(|(at, _)| *at == key)
            .map(|(_, value)| value)
    }
}

impl<T: Serialize> Serialize for Numbered<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (key, value) in &self.0 {
            map.serialize_entry(&key.to_string(), value)?;
        }
        map.end()
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Numbered<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let by_text = BTreeMap::<String, T>::deserialize(deserializer)?;
        let mut entries = Vec::with_capacity(by_text.len());
        for (key, value) in by_text {
            let number = key
                .parse::<u16>()
                .map_err(|_| D::Error::custom(format!("{key:?} is not a number")))?;
            entries.push((number, value));
        }
        entries.sort_by_key(|(key, _)| *key);
        Ok(Numbered(entries))
    }
}
