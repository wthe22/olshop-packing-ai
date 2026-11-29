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
fn a_sha256_is_64_lower_case_hex_characters() {
    let good = "a".repeat(64);
    assert!(Sha256::try_from(good).is_ok());
    for bad in [
        "A".repeat(64),
        "a".repeat(63),
        format!("{}g", "a".repeat(63)),
    ] {
        assert!(Sha256::try_from(bad.clone()).is_err(), "{bad}");
    }
    let json = format!("\"{}\"", "b".repeat(64));
    let sha: Sha256 = serde_json::from_str(&json).unwrap();
    assert_eq!(sha.as_str(), "b".repeat(64));
    assert!(serde_json::from_str::<Sha256>("\"xyz\"").is_err());
}
