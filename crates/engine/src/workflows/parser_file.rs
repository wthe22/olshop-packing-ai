//! Reading `parser.toml` (rules-file/parser.md): the couriers, the label profiles that name them,
//! the header images that are not couriers, the Order ID rules, the ship-by rules and the
//! packing-list headings. Every value is checked here, so a badly written rule stops the read with
//! its line named and never reaches a page: a pattern that is no regex or fits an empty text, an
//! empty keyword or caption, a date format that gives no whole date, a profile named twice, a
//! header image or a keyword given to two couriers.

use std::fmt;

use regex::Regex;
use serde::Deserialize;
use toml::Spanned;

use super::couriers::{code_fits, plain_error};
use super::load::File;
use super::logos::is_hash;
use super::{Courier, IdForm, IdRule, Logo, PARSER_SCHEMA, Profile, WorkflowsError, courier_name};
use crate::ids::CourierCode;
use crate::label::{Caption, DateFormat, ShipBy};
use crate::unknown::{UnknownKey, unknown_toml_keys};

/// The schema alone, checked before the rest: a file of another shape is named by its version.
#[derive(Deserialize)]
struct RawVersion {
    schema: Spanned<String>,
}

#[derive(Deserialize)]
struct RawParser {
    #[serde(rename = "schema")]
    _schema: Spanned<String>,
    #[serde(default)]
    couriers: Vec<RawCourier>,
    #[serde(default)]
    label_profile: Vec<RawProfile>,
    #[serde(default)]
    not_courier: RawNotCourier,
    #[serde(default)]
    order_id: Vec<RawIdRule>,
    #[serde(default)]
    ship_by: Vec<RawShipBy>,
    #[serde(default)]
    packing_list: RawPackingList,
}

#[derive(Deserialize)]
struct RawCourier {
    code: Spanned<String>,
    name: String,
}

#[derive(Deserialize)]
struct RawProfile {
    name: Spanned<String>,
    courier_code: Spanned<String>,
    #[serde(default)]
    logos: Vec<RawLogo>,
    #[serde(default)]
    tracking_id: Vec<RawIdRule>,
    #[serde(default)]
    keywords: Vec<Spanned<String>>,
    #[serde(default = "on")]
    enabled: bool,
}

fn on() -> bool {
    true
}

#[derive(Deserialize)]
struct RawLogo {
    hash: Spanned<String>,
    #[serde(default)]
    description: String,
}

#[derive(Deserialize)]
struct RawIdRule {
    caption: Option<Spanned<String>>,
    pattern: Spanned<String>,
    #[serde(default)]
    description: String,
}

#[derive(Deserialize)]
struct RawShipBy {
    caption: Spanned<String>,
    format: Spanned<String>,
    #[serde(default)]
    description: String,
}

#[derive(Default, Deserialize)]
struct RawNotCourier {
    #[serde(default)]
    logos: Vec<RawLogo>,
}

#[derive(Default, Deserialize)]
struct RawPackingList {
    #[serde(default)]
    text: Vec<Spanned<String>>,
}

/// What `parser.toml` holds, every check passed.
pub(super) struct Parser {
    pub(super) couriers: Vec<Courier>,
    pub(super) profiles: Vec<Profile>,
    pub(super) not_courier_logos: Vec<Logo>,
    pub(super) order_ids: Vec<IdRule>,
    pub(super) ship_by: Vec<ShipBy>,
    pub(super) packing_list_text: Vec<String>,
}

/// The keys of `parser.toml` this version does not read.
pub(super) fn unknown_keys(text: &str) -> Vec<UnknownKey> {
    unknown_toml_keys::<RawParser>(text)
}

/// What the owner does with a `parser.toml` of an older format.
const OLDER: &str = "The app migrates a 1.x file when it starts";

pub(super) fn read(file: &File) -> Result<Parser, WorkflowsError> {
    let version: RawVersion = file.parse()?;
    file.check_schema(&version.schema, PARSER_SCHEMA, Some(OLDER))?;
    let raw: RawParser = file.parse()?;
    let couriers = file.couriers(&raw.couriers)?;
    let profiles = file.profiles(&raw.label_profile, &couriers)?;
    let not_courier_logos = file.logos(&raw.not_courier.logos)?;
    file.each_once(&raw, &couriers)?;
    let order_ids = (raw.order_id.iter())
        .map(|rule| file.id_rule(rule))
        .collect::<Result<_, _>>()?;
    let ship_by = (raw.ship_by.iter())
        .map(|rule| {
            Ok(ShipBy {
                caption: file.caption_rule("caption", &rule.caption)?,
                format: file.date_format(&rule.format)?,
                description: rule.description.trim().to_string(),
            })
        })
        .collect::<Result<_, WorkflowsError>>()?;
    let packing_list_text = (raw.packing_list.text.iter())
        .map(|text| file.caption("text", text))
        .collect::<Result<_, _>>()?;
    Ok(Parser {
        couriers,
        profiles,
        not_courier_logos,
        order_ids,
        ship_by,
        packing_list_text,
    })
}

/// What opens a look-ahead or a look-behind: the regex crate has neither, and the window's own check
/// takes both.
const LOOK_AROUND: [&str; 4] = ["(?=", "(?!", "(?<=", "(?<!"];

/// Why a text cannot be an ID pattern; shown in words that follow the pattern.
pub(super) enum FormFault {
    LookAround,
    /// No regex, with the regex crate's reason: the window took the pattern, so the reason is all
    /// that says what is wrong.
    NotRegex(String),
    MatchesEmpty,
}

impl fmt::Display for FormFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormFault::LookAround => {
                f.write_str("cannot be used: look-ahead and look-behind are not supported")
            }
            FormFault::NotRegex(why) => write!(f, "is not a valid regex: {why}"),
            FormFault::MatchesEmpty => {
                f.write_str("also matches empty text, so it would match every word")
            }
        }
    }
}

/// Why `source` cannot be an ID pattern; `None` when it can.
/// It is compiled as written first: wrapped to be matched whole, a stray `)` would make another
/// regex of it (`a)|(b` would fit any word starting with `a`). A pattern an empty text fits would
/// fit every word.
pub(super) fn form_fault(source: &str) -> Option<FormFault> {
    let full = Regex::new(source).and_then(|_| Regex::new(&format!("^(?:{source})$")));
    match full {
        Err(_) if LOOK_AROUND.iter().any(|open| source.contains(open)) => {
            Some(FormFault::LookAround)
        }
        Err(error) => Some(FormFault::NotRegex(plain_error(&error))),
        Ok(full) if full.is_match("") => Some(FormFault::MatchesEmpty),
        Ok(_) => None,
    }
}

/// The ID form of a pattern [`form_fault`] passed.
fn id_form(source: &str) -> IdForm {
    IdForm {
        source: source.to_string(),
        full: Regex::new(&format!("^(?:{source})$")).expect("form_fault built it"),
        unanchored: Regex::new(source).expect("form_fault built it"),
    }
}

/// Whom a header image or a keyword names: a courier by its code, or `[not_courier]`; and the place
/// that lists it, as the Parse rules page titles it.
#[derive(Clone, Copy)]
struct Owner<'a> {
    code: &'a str,
    place: &'a str,
}

const NOT_COURIERS: Owner<'static> = Owner {
    code: "[not_courier]",
    place: "Not couriers",
};

impl File<'_> {
    fn couriers(&self, raw: &[RawCourier]) -> Result<Vec<Courier>, WorkflowsError> {
        let mut couriers: Vec<Courier> = Vec::new();
        for entry in raw {
            let code = entry.code.get_ref();
            if !code_fits(code) {
                return Err(self.error(
                    &entry.code.span(),
                    format!("the Courier ID {code:?} may have only small letters, numbers and -"),
                ));
            }
            if couriers.iter().any(|known| known.code.as_str() == code) {
                return Err(self.error(
                    &entry.code.span(),
                    format!("two couriers have the Courier ID {code:?}"),
                ));
            }
            couriers.push(Courier {
                code: CourierCode::new(code),
                name: entry.name.clone(),
            });
        }
        Ok(couriers)
    }

    fn profiles(
        &self,
        raw: &[RawProfile],
        couriers: &[Courier],
    ) -> Result<Vec<Profile>, WorkflowsError> {
        let mut profiles: Vec<Profile> = Vec::new();
        for entry in raw {
            let name = self.caption("name", &entry.name)?;
            let code = entry.courier_code.get_ref();
            let twice = (profiles.iter()).any(|known| {
                known.courier.as_str() == code.as_str() && known.name.eq_ignore_ascii_case(&name)
            });
            if twice {
                return Err(self.error(
                    &entry.name.span(),
                    format!("profile {name:?} of courier {code:?} twice"),
                ));
            }
            if !couriers.iter().any(|known| known.code.as_str() == code) {
                return Err(self.error(
                    &entry.courier_code.span(),
                    format!("courier_code {code:?} names no courier"),
                ));
            }
            profiles.push(Profile {
                name,
                courier: CourierCode::new(code),
                logos: self.logos(&entry.logos)?,
                tracking_ids: (entry.tracking_id.iter())
                    .map(|rule| self.id_rule(rule))
                    .collect::<Result<_, _>>()?,
                keywords: (entry.keywords.iter())
                    .map(|word| self.caption("keywords", word))
                    .collect::<Result<_, _>>()?,
                enabled: entry.enabled,
            });
        }
        Ok(profiles)
    }

    fn logos(&self, raw: &[RawLogo]) -> Result<Vec<Logo>, WorkflowsError> {
        raw.iter()
            .map(|logo| {
                Ok(Logo {
                    hash: self.hash(&logo.hash)?,
                    description: logo.description.trim().to_string(),
                })
            })
            .collect()
    }

    fn hash(&self, hash: &Spanned<String>) -> Result<String, WorkflowsError> {
        let value = hash.get_ref();
        if is_hash(value) {
            Ok(value.clone())
        } else {
            Err(self.error(
                &hash.span(),
                format!("{value:?} is not a hash of 16 lower-case hex characters"),
            ))
        }
    }

    /// A header image or a keyword given to two couriers' profiles that are on, or to one and to
    /// `[not_courier]`, would name either: refused at its second place. Twice for one courier names
    /// that courier still, and a profile that is off is as if it were not written.
    fn each_once(&self, raw: &RawParser, couriers: &[Courier]) -> Result<(), WorkflowsError> {
        let on: Vec<(&RawProfile, String)> = (raw.label_profile.iter())
            .filter(|entry| entry.enabled)
            .map(|entry| {
                let courier = courier_name(couriers, entry.courier_code.get_ref());
                (
                    entry,
                    format!("{courier} · {}", entry.name.get_ref().trim()),
                )
            })
            .collect();
        let mut images: Vec<(&str, Owner<'_>)> = Vec::new();
        let mut words: Vec<(&str, Owner<'_>)> = Vec::new();
        for (entry, place) in &on {
            let owner = Owner {
                code: entry.courier_code.get_ref(),
                place,
            };
            for logo in &entry.logos {
                self.once(&mut images, &logo.hash, owner, "logo")?;
            }
            for word in &entry.keywords {
                self.once(&mut words, word, owner, "keyword")?;
            }
        }
        for logo in &raw.not_courier.logos {
            self.once(&mut images, &logo.hash, NOT_COURIERS, "logo")?;
        }
        Ok(())
    }

    fn once<'r>(
        &self,
        seen: &mut Vec<(&'r str, Owner<'r>)>,
        value: &'r Spanned<String>,
        owner: Owner<'r>,
        what: &str,
    ) -> Result<(), WorkflowsError> {
        let text = value.get_ref().trim();
        match seen.iter().find(|(known, _)| *known == text) {
            Some((_, first)) if first.code != owner.code => Err(self.error(
                &value.span(),
                format!(
                    "The {what} {text:?} is listed under both {} and {}. Remove it from one of them.",
                    first.place, owner.place
                ),
            )),
            Some(_) => Ok(()),
            None => {
                seen.push((text, owner));
                Ok(())
            }
        }
    }

    /// A caption, a name or a marker text: words, never empty.
    fn caption(&self, key: &str, caption: &Spanned<String>) -> Result<String, WorkflowsError> {
        let words = caption.get_ref().trim();
        if words.is_empty() {
            return Err(self.error(
                &caption.span(),
                format!("{key}: an empty text finds nothing"),
            ));
        }
        Ok(words.to_string())
    }

    /// A caption the label prints, with what finds it.
    fn caption_rule(
        &self,
        key: &str,
        caption: &Spanned<String>,
    ) -> Result<Caption, WorkflowsError> {
        let words = self.caption(key, caption)?;
        Caption::try_new(&words)
            .ok_or_else(|| self.error(&caption.span(), format!("{key}: too long to look for")))
    }

    fn date_format(&self, format: &Spanned<String>) -> Result<DateFormat, WorkflowsError> {
        let source = format.get_ref().trim();
        DateFormat::new(source).ok_or_else(|| {
            self.error(
                &format.span(),
                format!(
                    "format {source:?} does not give a whole date: use day, month and year, like %d-%m-%Y"
                ),
            )
        })
    }

    fn id_rule(&self, rule: &RawIdRule) -> Result<IdRule, WorkflowsError> {
        let caption = match &rule.caption {
            Some(caption) => Some(self.caption_rule("caption", caption)?),
            None => None,
        };
        let source = rule.pattern.get_ref();
        if let Some(fault) = form_fault(source) {
            return Err(self.error(&rule.pattern.span(), format!("pattern {source:?} {fault}")));
        }
        Ok(IdRule {
            caption,
            form: id_form(source),
            description: rule.description.trim().to_string(),
        })
    }
}
