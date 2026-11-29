//! The logo prompt's question about an instant tag no courier holds: *I don't know* asks no more,
//! *Not a courier* is refused, a courier's name goes into its `instant_tags`.

use std::fs;

use packing_engine::ids::OrderId;
use packing_engine::orders::{LogoAnswer, UnseenTag};
use packing_engine::workflows::PARSER_FILE;

use super::super::logo::answer_tag;
use super::{read, skipped, started};

#[test]
fn a_tag_answer_is_remembered_in_its_couriers_instant_tags() {
    let Some((program, state, _guard)) = started("app-tag") else {
        return skipped();
    };
    let first = read(&state);
    assert!(first.tags.is_empty(), "the fixtures carry no instant label");
    let unseen = |tag: &str| UnseenTag {
        tag: tag.into(),
        pages: 1,
        order_ids: vec![OrderId::new("580000000000000101")],
    };
    state
        .with_draft(|open| {
            open.draft.unseen_tags = vec![unseen("GRB"), unseen("BLZ")];
            Ok(())
        })
        .unwrap();

    let passed = answer_tag(&state, "BLZ", &LogoAnswer::Skip).unwrap();
    let asked: Vec<&str> = passed.tags.iter().map(|tag| tag.tag.as_str()).collect();
    assert_eq!(asked, ["GRB"], "*I don't know* asks no more");
    let refused = answer_tag(&state, "GRB", &LogoAnswer::NotCourier)
        .err()
        .unwrap();
    assert_eq!(refused, "An instant label's tag names its courier.");
    let nobody = LogoAnswer::Courier {
        name: "Nobody".into(),
    };
    assert!(answer_tag(&state, "GRB", &nobody).is_err());

    let grab = LogoAnswer::Courier {
        name: "Grab".into(),
    };
    let named = answer_tag(&state, "GRB", &grab).unwrap();
    assert!(
        named.tags.is_empty(),
        "the copies were read again with the new rules"
    );
    let rules = fs::read_to_string(program.path().join("data").join(PARSER_FILE)).unwrap();
    assert!(rules.contains("\"Same-day\", \"GRB\""), "{rules}");
}
