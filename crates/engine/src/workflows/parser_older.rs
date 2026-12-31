//! A `parser.toml` of format 1.x (the couriers' classifiers, `[order_id] forms`, `[ship_by]
//! captions`) brought to the 2.0 rules: label profiles, ordered lists and ship-by formats. The
//! owner's migration at start does it, and the old file is kept beside the new one; a key of the old
//! file that 2.0 does not read is dropped.

use serde::Deserialize;

use super::couriers::DEFAULT_PROFILE;
use super::load::File;
use super::parser_render::render;
use super::{
    BUNDLED_CONFIG, Courier, IdRule, Logo, PARSER_FILE, Workflows, WorkflowsError, load_bundled,
    load_workflows,
};
use crate::ids::CourierCode;
use crate::schema::Schema;

/// The code of the instant courier a file from before one Instant courier does not name.
const INSTANT: &str = "instant";
/// The couriers of the instant labels, whose bundled profiles that older file lacks.
const INSTANT_COURIERS: [&str; 2] = ["gojek", INSTANT];
/// The two date forms a 1.x ship-by caption read.
const OLD_SHIP_BY_FORMATS: [&str; 2] = ["%d/%m/%Y", "%d-%m-%Y"];

#[derive(Deserialize)]
struct Version {
    schema: String,
}

#[derive(Deserialize)]
struct Old {
    #[serde(default)]
    couriers: Vec<OldCourier>,
    #[serde(default)]
    courier_classifier: Vec<OldClassifier>,
    #[serde(default)]
    not_courier: OldLogos,
    order_id: Option<OldOrderId>,
    ship_by: Option<OldShipBy>,
    packing_list: Option<OldPackingList>,
}

#[derive(Deserialize)]
struct OldCourier {
    code: String,
    name: String,
}

#[derive(Deserialize)]
struct OldClassifier {
    courier_code: String,
    #[serde(default)]
    logos: Vec<String>,
    #[serde(default)]
    shapes: Vec<String>,
    tracking_id: Option<String>,
    tracking_caption: Option<String>,
    #[serde(default)]
    text: Vec<String>,
    instant_tags: Option<toml::Value>,
}

#[derive(Default, Deserialize)]
struct OldLogos {
    #[serde(default)]
    logos: Vec<String>,
}

#[derive(Deserialize)]
struct OldOrderId {
    #[serde(default)]
    forms: Vec<String>,
    captioned: Option<Vec<OldCaptioned>>,
}

#[derive(Deserialize)]
struct OldCaptioned {
    caption: String,
    form: String,
}

#[derive(Deserialize)]
struct OldShipBy {
    #[serde(default)]
    captions: Vec<String>,
}

#[derive(Deserialize)]
struct OldPackingList {
    text: Option<Vec<String>>,
}

/// A tracking-ID or Order ID rule as it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Rule {
    pub(super) caption: Option<String>,
    pub(super) pattern: String,
    pub(super) description: String,
}

impl From<&IdRule> for Rule {
    fn from(rule: &IdRule) -> Self {
        Rule {
            caption: rule.caption.as_ref().map(|caption| caption.words.clone()),
            pattern: rule.form.source.clone(),
            description: rule.description.clone(),
        }
    }
}

/// A ship-by rule as it is written.
#[derive(Clone, Debug)]
pub(super) struct ShipRule {
    pub(super) caption: String,
    pub(super) format: String,
    pub(super) description: String,
}

/// A label profile as it is written.
#[derive(Clone, Debug)]
pub(super) struct ProfileRules {
    pub(super) name: String,
    pub(super) courier: String,
    pub(super) logos: Vec<Logo>,
    pub(super) tracking_ids: Vec<Rule>,
    pub(super) keywords: Vec<String>,
}

/// The 2.0 `parser.toml` as it is written.
pub(super) struct Converted {
    pub(super) couriers: Vec<Courier>,
    pub(super) profiles: Vec<ProfileRules>,
    pub(super) not_courier: Vec<Logo>,
    pub(super) order_ids: Vec<Rule>,
    pub(super) ship_by: Vec<ShipRule>,
    pub(super) packing_list: Vec<String>,
}

/// The `schema` of a `parser.toml` of format 1.x (`1.0`), none for any other text.
pub fn older_parser(text: &str) -> Option<String> {
    let found = toml::from_str::<Version>(text).ok()?.schema;
    (Schema::new(1, 0).fit(Schema::parse(&found)?) == crate::schema::SchemaFit::Reads)
        .then_some(found)
}

/// A `parser.toml` of format 1.x as a 2.0 text, not yet checked: the old file's own couriers,
/// header images, Order ID forms, ship-by captions and headings are all kept. The error is the old
/// text's, at its line.
pub fn convert_parser(text: &str) -> Result<String, WorkflowsError> {
    let file = File {
        name: PARSER_FILE,
        text,
    };
    if older_parser(text).is_none() {
        return Err(file.error_at(0, "the file is not in format 1.x".to_string()));
    }
    let old: Old = file.parse()?;
    Ok(render(&convert(&old, &load_bundled())))
}

/// [`convert_parser`], checked: the 2.0 text loads with the bundled config, or the failed check is
/// the error, at its line in the converted text.
pub fn migrate_parser(text: &str) -> Result<String, WorkflowsError> {
    let written = convert_parser(text)?;
    load_workflows(&written, BUNDLED_CONFIG)?;
    Ok(written)
}

fn convert(old: &Old, bundled: &Workflows) -> Converted {
    let mut couriers: Vec<Courier> = (old.couriers.iter())
        .map(|courier| Courier {
            code: CourierCode::new(&courier.code),
            name: courier.name.clone(),
        })
        .collect();
    let mut profiles = profiles_of(&old.courier_classifier, bundled);
    if (old.courier_classifier.iter()).any(|classifier| classifier.instant_tags.is_some()) {
        add_instant(&mut couriers, &mut profiles, bundled);
    }
    let packing_list = (old.packing_list.as_ref())
        .and_then(|list| list.text.clone())
        .unwrap_or_else(|| bundled.packing_list_text.clone());
    Converted {
        couriers,
        profiles,
        not_courier: (old.not_courier.logos.iter())
            .map(|hash| logo(bundled, hash))
            .collect(),
        order_ids: order_ids(old.order_id.as_ref(), bundled),
        ship_by: ship_by(old.ship_by.as_ref(), bundled),
        packing_list,
    }
}

/// A header image with what the bundled rules say of it, nothing when they do not know it.
fn logo(bundled: &Workflows, hash: &str) -> Logo {
    let known = (bundled.profiles.iter().flat_map(|profile| &profile.logos))
        .chain(&bundled.not_courier_logos)
        .find(|logo| logo.hash == hash);
    Logo {
        hash: hash.to_string(),
        description: known.map_or_else(String::new, |logo| logo.description.clone()),
    }
}

/// A profile for each classifier that names a logo, a tracking ID or a keyword, named
/// `Default`, `Default 2`, … among its courier's.
fn profiles_of(classifiers: &[OldClassifier], bundled: &Workflows) -> Vec<ProfileRules> {
    let mut profiles: Vec<ProfileRules> = Vec::new();
    for classifier in classifiers {
        let logos: Vec<Logo> = (classifier.logos.iter().chain(&classifier.shapes))
            .map(|hash| logo(bundled, hash))
            .collect();
        let tracking_ids: Vec<Rule> = (classifier.tracking_id.iter())
            .filter(|pattern| !pattern.is_empty())
            .map(|pattern| Rule {
                caption: classifier.tracking_caption.clone(),
                pattern: pattern.clone(),
                description: String::new(),
            })
            .collect();
        if logos.is_empty() && tracking_ids.is_empty() && classifier.text.is_empty() {
            continue;
        }
        let own = (profiles.iter())
            .filter(|profile| profile.courier == classifier.courier_code)
            .count();
        profiles.push(ProfileRules {
            name: match own {
                0 => DEFAULT_PROFILE.to_string(),
                _ => format!("{DEFAULT_PROFILE} {}", own + 1),
            },
            courier: classifier.courier_code.clone(),
            logos,
            tracking_ids,
            keywords: classifier.text.clone(),
        });
    }
    profiles
}

/// What the owners of a file from before one Instant courier were asked to add: the Instant
/// courier, and the pickup-code rules of the instant couriers the file has, merged into the
/// courier's first profile or added as the bundled profile.
fn add_instant(couriers: &mut Vec<Courier>, profiles: &mut Vec<ProfileRules>, bundled: &Workflows) {
    let has = |couriers: &[Courier], code: &str| couriers.iter().any(|c| c.code.as_str() == code);
    if !has(couriers, INSTANT)
        && let Some(courier) = bundled.couriers.iter().find(|c| c.code.as_str() == INSTANT)
    {
        couriers.push(courier.clone());
    }
    for code in INSTANT_COURIERS
        .into_iter()
        .filter(|code| has(couriers, code))
    {
        for from in bundled
            .profiles
            .iter()
            .filter(|p| p.courier.as_str() == code)
        {
            let rules: Vec<Rule> = from.tracking_ids.iter().map(Rule::from).collect();
            match profiles.iter_mut().find(|own| own.courier == code) {
                Some(own) => {
                    for rule in rules {
                        let held = own.tracking_ids.iter();
                        if !held
                            .clone()
                            .any(|r| (&r.caption, &r.pattern) == (&rule.caption, &rule.pattern))
                        {
                            own.tracking_ids.push(rule);
                        }
                    }
                    for word in &from.keywords {
                        if !own.keywords.contains(word) {
                            own.keywords.push(word.clone());
                        }
                    }
                }
                None => profiles.push(ProfileRules {
                    name: from.name.clone(),
                    courier: code.to_string(),
                    logos: from.logos.clone(),
                    tracking_ids: rules,
                    keywords: from.keywords.clone(),
                }),
            }
        }
    }
}

/// The Order ID rules: the file's forms, then its captioned forms; a file with no captioned form
/// (one from before they were bundled) takes the bundled rules, its forms after the first.
fn order_ids(old: Option<&OldOrderId>, bundled: &Workflows) -> Vec<Rule> {
    let rule = |caption: Option<&String>, pattern: &String| Rule {
        caption: caption.cloned(),
        pattern: pattern.clone(),
        description: String::new(),
    };
    let from_bundled: Vec<Rule> = bundled.order_ids.iter().map(Rule::from).collect();
    let Some(old) = old else {
        return from_bundled;
    };
    if let Some(captioned) = &old.captioned {
        let forms = old.forms.iter().map(|form| rule(None, form));
        let captioned = (captioned.iter()).map(|c| rule(Some(&c.caption), &c.form));
        return forms.chain(captioned).collect();
    }
    let new = (old.forms.iter())
        .filter(|form| {
            !(from_bundled.iter()).any(|held| held.caption.is_none() && &held.pattern == *form)
        })
        .map(|form| rule(None, form));
    let mut rules = from_bundled.clone();
    let at = rules.len().min(1);
    rules.splice(at..at, new);
    rules
}

/// The ship-by rules: the bundled rule of a caption the bundled rules hold, else both date forms
/// 1.x read; the bundled rules when the file names no caption.
fn ship_by(old: Option<&OldShipBy>, bundled: &Workflows) -> Vec<ShipRule> {
    let from_bundled = |rule: &crate::label::ShipBy| ShipRule {
        caption: rule.caption.words.clone(),
        format: rule.format.source.clone(),
        description: rule.description.clone(),
    };
    let captions = old.map(|old| old.captions.as_slice()).unwrap_or_default();
    if captions.is_empty() {
        return bundled.ship_by.iter().map(from_bundled).collect();
    }
    let mut rules = Vec::new();
    for caption in captions {
        match bundled
            .ship_by
            .iter()
            .find(|rule| rule.caption.words == caption.trim())
        {
            Some(rule) => rules.push(from_bundled(rule)),
            None => rules.extend(OLD_SHIP_BY_FORMATS.iter().map(|format| ShipRule {
                caption: caption.clone(),
                format: format.to_string(),
                description: String::new(),
            })),
        }
    }
    rules
}
