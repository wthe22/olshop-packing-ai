use super::*;

#[test]
fn a_left_out_copy_stores_its_reason_and_what_was_kept() {
    let repeat = r#"{"order_id":"580000000000000001","pdf":2,"page_start":5,"page_end":5,"reason":"repeat","kept":{"pdf":1,"page_start":3}}"#;
    let copy: LeftOutCopy = serde_json::from_str(repeat).unwrap();
    assert_eq!(
        copy.reason,
        LeftOutReason::Repeat {
            pdf: PdfId::new(1),
            page_start: 3
        }
    );
    assert_eq!(serde_json::to_string(&copy).unwrap(), repeat);

    let earlier = r#"{"order_id":"580000000000000002","pdf":1,"page_start":7,"page_end":8,"reason":"saved_earlier","kept":{"batch":1}}"#;
    let copy: LeftOutCopy = serde_json::from_str(earlier).unwrap();
    assert_eq!(
        copy.reason,
        LeftOutReason::SavedEarlier {
            batch: BatchId::new(1)
        }
    );
    assert_eq!(serde_json::to_string(&copy).unwrap(), earlier);

    let none_kept = r#"{"order_id":"580000000000000003","pdf":1,"page_start":9,"page_end":9,"reason":"repeat_none_kept"}"#;
    let copy: LeftOutCopy = serde_json::from_str(none_kept).unwrap();
    assert_eq!(copy.reason, LeftOutReason::RepeatNoneKept);
    assert_eq!(serde_json::to_string(&copy).unwrap(), none_kept);
}

#[test]
fn a_sha256_is_any_text_but_an_empty_one_and_its_short_form_at_most_12_characters() {
    for kept in ["a".repeat(64), "A".repeat(63), "made-up".to_string()] {
        assert!(Sha256::try_from(kept.clone()).is_ok(), "{kept}");
    }
    for empty in ["", "  "] {
        assert!(Sha256::try_from(empty.to_string()).is_err(), "{empty:?}");
    }
    let json = format!("\"{}\"", "b".repeat(64));
    let sha: Sha256 = serde_json::from_str(&json).unwrap();
    assert_eq!(sha.short(), "b".repeat(12));
    let made_up: Sha256 = serde_json::from_str("\"xyz\"").unwrap();
    assert_eq!(made_up.short(), "xyz");
    assert!(serde_json::from_str::<Sha256>("\"\"").is_err());
}
