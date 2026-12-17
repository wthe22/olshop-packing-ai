//! *Try disabled*: the orders no label profile that is on names are tried with each one that is
//! off; one that fits is used for this batch only, or switched on for every read.

use std::fs;

use packing_engine::workflows::PARSER_FILE;
use serde_json::Value;

use super::super::disabled::{Asked, enable, try_disabled, use_disabled};
use super::{read, skipped, started};

/// The order IDs of the read's courier questions.
fn unnamed(read: &Value) -> Vec<String> {
    (read["questions"]["couriers"].as_array().unwrap().iter())
        .flat_map(|asked| asked["order_ids"].as_array().unwrap().iter())
        .map(|id| id.as_str().unwrap().to_string())
        .collect()
}

/// The fixture's label whose clues name no courier, with every profile on.
const NAMELESS: &str = "580000000000000103";

#[test]
fn a_disabled_profile_that_fits_is_used_for_the_batch_or_switched_on() {
    let Some((program, state, _guard)) = started("app-disabled") else {
        return skipped();
    };
    let file = program.path().join("data").join(PARSER_FILE);
    let on = fs::read_to_string(&file).unwrap();
    let words = "keywords = [\"jet.co.id\"]\n";
    let off = on.replacen(words, &format!("{words}enabled = false\n"), 1);
    assert_ne!(off, on);
    fs::write(&file, &off).unwrap();

    let shown = serde_json::to_value(read(&state)).unwrap();
    assert_eq!(shown["any_disabled"], true);
    let ids: Vec<String> = (unnamed(&shown).into_iter())
        .filter(|id| id != NAMELESS)
        .collect();
    assert_eq!(ids.len(), 2, "J&T's labels name no courier: {shown}");
    let asked = Asked::Orders {
        order_ids: ids.clone(),
    };
    let fits = serde_json::to_value(try_disabled(&state, &asked).unwrap()).unwrap();
    assert_eq!(fits.as_array().unwrap().len(), 1, "{fits}");
    assert_eq!(fits[0]["courier_name"], "J&T Express");
    assert_eq!(fits[0]["name"], "Default");
    assert_eq!(fits[0]["orders"], ids.len());
    assert_eq!(fits[0]["asked"], ids.len());
    let none = Asked::Orders { order_ids: vec![] };
    assert!(try_disabled(&state, &none).unwrap().is_empty());
    assert!(use_disabled(&state, &none, "jnt-express", "Default").is_err());

    // Used: these orders are named in this batch; the profile stays off.
    let used =
        serde_json::to_value(use_disabled(&state, &asked, "jnt-express", "Default").unwrap())
            .unwrap();
    assert_eq!(unnamed(&used), [NAMELESS], "{used}");
    assert!(
        (used["questions"]["tracking_ids"].as_array().unwrap().iter())
            .all(|question| !ids.contains(&question["order_id"].as_str().unwrap().to_string())),
        "the tracking IDs it reads are given too: {used}"
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), off);

    // Enabled: written into the file, every order read with it.
    read(&state);
    let enabled = serde_json::to_value(enable(&state, "jnt-express", "Default").unwrap()).unwrap();
    assert_eq!(unnamed(&enabled), [NAMELESS], "{enabled}");
    assert_eq!(enabled["any_disabled"], false);
    assert_eq!(fs::read_to_string(&file).unwrap(), on);
}
