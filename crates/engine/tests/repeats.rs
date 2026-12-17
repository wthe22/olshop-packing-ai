//! Copies → orders (03-plan.md steps 7–8, duplicates.md): the already-saved guard, repeats and
//! what they differ in, the copy picked and what is left out, and the inputs that hold the same orders.

use std::collections::BTreeMap;

use packing_engine::copies::Copy;
use packing_engine::ids::{BatchId, CourierCode, OrderId, TrackingId};
use packing_engine::repeats::{
    ChoiceError, Choices, Difference, LeftOut, LeftOutBecause, Repeat, SavedCopy, same_inputs,
    sort_out,
};
use testkit::slip_line;

fn id(order: u32) -> OrderId {
    OrderId::new(format!("5800000000000000{order:02}"))
}

/// A one-page copy of `order` at `page` of `input`; its fingerprint is `print`.
fn copy(order: u32, input: usize, page: u16, print: u64) -> Copy {
    let mut copy = testkit::copy(
        id(order).as_str(),
        input,
        page,
        vec![slip_line("Sepatu", "", "", 1)],
    );
    copy.tracking_id = Some(TrackingId::new(format!("JY00000000{order:02}")));
    copy.total_quantity = Some(1);
    copy.fingerprints = vec![print];
    copy
}

/// `copy` as batch 1 of the date saved it.
fn saved_as(copy: &Copy) -> SavedCopy {
    SavedCopy {
        batch: BatchId::new(1),
        tracking_id: copy.tracking_id.clone(),
        courier: copy.courier.clone(),
        pages: copy.page_end - copy.page_start + 1,
    }
}

fn saved_earlier(copy: usize) -> LeftOut {
    LeftOut {
        copy,
        because: LeftOutBecause::SavedEarlier {
            batch: BatchId::new(1),
        },
    }
}

fn repeat_left_out(copy: usize, kept: usize) -> LeftOut {
    LeftOut {
        copy,
        because: LeftOutBecause::Repeat { kept: Some(kept) },
    }
}

#[test]
fn orders_with_one_copy_are_kept_as_they_are() {
    let copies = [copy(1, 0, 1, 10), copy(2, 0, 2, 20), copy(3, 1, 1, 30)];
    let orders = sort_out(&copies, &BTreeMap::new(), &Choices::default()).unwrap();
    assert_eq!(orders.kept, [0, 1, 2]);
    assert!(orders.left_out.is_empty() && orders.repeats.is_empty());
}

#[test]
fn a_second_copy_right_after_the_first_is_a_repeat_and_the_first_stays() {
    let copies = [copy(1, 0, 1, 10), copy(1, 0, 2, 10), copy(2, 0, 3, 20)];
    let orders = sort_out(&copies, &BTreeMap::new(), &Choices::default()).unwrap();
    assert_eq!(orders.kept, [0, 2]);
    assert_eq!(orders.left_out, [repeat_left_out(1, 0)]);
    assert_eq!(orders.repeats[0].difference, None, "the same pages");
    assert_eq!(orders.repeat_counts(&copies), (1, 1, 1));
}

/// Input 0 holds orders 1 and 2, input 1 orders 2 and 3: the two inputs repeat each other.
fn across_two_inputs() -> [Copy; 4] {
    [
        copy(1, 0, 1, 10),
        copy(2, 0, 2, 20),
        copy(2, 1, 1, 20),
        copy(3, 1, 2, 30),
    ]
}

#[test]
fn a_repeat_keeps_its_first_copy_or_the_one_picked() {
    let copies = across_two_inputs();
    let cases = [
        ("not picked: the first", Choices::default(), 1, 2),
        (
            "the second picked",
            Choices {
                by_hand: BTreeMap::from([(id(2), Some(2))]),
            },
            2,
            1,
        ),
        (
            "the first picked",
            Choices {
                by_hand: BTreeMap::from([(id(2), Some(1))]),
            },
            1,
            2,
        ),
    ];
    for (what, choices, kept, left) in cases {
        let orders = sort_out(&copies, &BTreeMap::new(), &choices).expect(what);
        let mut want = vec![0, kept, 3];
        want.sort_unstable();
        assert_eq!(orders.kept, want, "{what}");
        assert_eq!(orders.left_out, [repeat_left_out(left, kept)], "{what}");
    }
}

#[test]
fn a_repeat_left_out_keeps_none_of_its_copies() {
    let copies = across_two_inputs();
    let none_kept = |copy| LeftOut {
        copy,
        because: LeftOutBecause::Repeat { kept: None },
    };
    let orders = sort_out(
        &copies,
        &BTreeMap::new(),
        &Choices {
            by_hand: BTreeMap::from([(id(2), None)]),
        },
    )
    .unwrap();
    assert_eq!(orders.kept, [0, 3]);
    assert_eq!(orders.left_out, [none_kept(1), none_kept(2)]);
    assert_eq!(orders.repeat_counts(&copies), (1, 2, 2));
}

#[test]
fn a_choice_that_leaves_out_every_order_is_refused() {
    let copies = [copy(1, 0, 1, 10), copy(1, 1, 1, 10)];
    let error = sort_out(
        &copies,
        &BTreeMap::new(),
        &Choices {
            by_hand: BTreeMap::from([(id(1), None)]),
        },
    )
    .unwrap_err();
    assert_eq!(error, ChoiceError::NothingKept);
    assert!(error.to_string().contains("Every order"));
}

#[test]
fn a_pick_of_another_orders_copy_is_refused() {
    let copies = [copy(1, 0, 1, 10), copy(1, 0, 2, 10), copy(2, 1, 1, 20)];
    let not_a_copy = Choices {
        by_hand: BTreeMap::from([(id(1), Some(2))]),
    };
    let error = sort_out(&copies, &BTreeMap::new(), &not_a_copy).unwrap_err();
    assert_eq!(
        error,
        ChoiceError::NotACopy {
            order_id: id(1),
            copy: 2
        }
    );
    assert!(error.to_string().contains("copy 2 is not a copy"));
}

#[test]
fn an_order_saved_earlier_as_it_prints_loses_every_copy_and_is_no_repeat() {
    let copies = [copy(1, 0, 1, 10), copy(1, 0, 2, 10), copy(2, 0, 3, 20)];
    let saved = BTreeMap::from([(id(1), saved_as(&copies[0]))]);
    let orders = sort_out(&copies, &saved, &Choices::default()).unwrap();
    assert_eq!(orders.kept, [2]);
    assert_eq!(orders.left_out, [saved_earlier(0), saved_earlier(1)]);
    assert!(orders.repeats.is_empty());
}

#[test]
fn an_order_saved_earlier_with_another_label_keeps_none_until_the_owner_saves_it_again() {
    let mut changed = copy(1, 0, 1, 10);
    changed.tracking_id = Some(TrackingId::new("TKP0000000301"));
    let copies = [changed, copy(2, 0, 2, 20)];
    let saved = BTreeMap::from([(id(1), saved_as(&copy(1, 0, 1, 10)))]);
    let orders = sort_out(&copies, &saved, &Choices::default()).unwrap();
    assert_eq!(orders.kept, [1]);
    assert_eq!(orders.left_out, [saved_earlier(0)]);
    assert_eq!(
        orders.repeats,
        [Repeat {
            order_id: id(1),
            copies: vec![0],
            difference: Some(Difference::TrackingId),
            saved: Some(BatchId::new(1)),
        }]
    );
    assert_eq!(
        orders.repeat_counts(&copies),
        (0, 0, 0),
        "no repeat in the files"
    );

    let pick = |copy| Choices {
        by_hand: BTreeMap::from([(id(1), copy)]),
    };
    let again = sort_out(&copies, &saved, &pick(Some(0))).unwrap();
    assert_eq!((again.kept, again.left_out), (vec![0, 1], vec![]));
    let kept_there = sort_out(&copies, &saved, &pick(None)).unwrap();
    assert_eq!(kept_there.left_out, [saved_earlier(0)]);
}

#[test]
fn a_batch_of_only_a_changed_saved_order_opens_but_cannot_leave_it_out() {
    let mut changed = copy(1, 0, 1, 10);
    changed.courier = Some(CourierCode::new("idx"));
    let copies = [changed];
    let saved = BTreeMap::from([(id(1), saved_as(&copy(1, 0, 1, 10)))]);
    let orders = sort_out(&copies, &saved, &Choices::default()).unwrap();
    assert!(orders.kept.is_empty());
    assert_eq!(orders.repeats[0].difference, Some(Difference::Courier));
    let none = Choices {
        by_hand: BTreeMap::from([(id(1), None)]),
    };
    assert_eq!(
        sort_out(&copies, &saved, &none).unwrap_err(),
        ChoiceError::NothingKept
    );
}

#[test]
fn a_saved_copy_names_what_a_copy_prints_otherwise() {
    let saved = saved_as(&copy(1, 0, 1, 10));
    let mut longer = copy(1, 0, 1, 10);
    longer.page_end = 2;
    let mut courier = copy(1, 0, 1, 10);
    courier.courier = Some(CourierCode::new("idx"));
    assert_eq!(
        saved.difference(&copy(1, 3, 7, 99)),
        None,
        "the same label, elsewhere"
    );
    assert_eq!(saved.difference(&longer), Some(Difference::PageCount));
    assert_eq!(saved.difference(&courier), Some(Difference::Courier));
}

#[test]
fn an_order_saved_again_later_names_what_it_prints_otherwise() {
    let earlier = saved_as(&copy(1, 0, 1, 10));
    let mut tracking = copy(1, 0, 1, 10);
    tracking.tracking_id = Some(TrackingId::new("JY0000000099"));
    let mut longer = copy(1, 0, 1, 10);
    longer.page_end = 2;
    assert_eq!(earlier.difference_from(&saved_as(&copy(1, 3, 4, 99))), None);
    assert_eq!(
        earlier.difference_from(&saved_as(&tracking)),
        Some(Difference::TrackingId)
    );
    assert_eq!(
        earlier.difference_from(&saved_as(&longer)),
        Some(Difference::PageCount)
    );
}

#[test]
fn the_first_difference_of_a_repeat_is_named() {
    let mut tracking = copy(1, 0, 2, 10);
    tracking.tracking_id = Some(TrackingId::new("JY0000000099"));
    let mut lines = copy(1, 0, 2, 10);
    lines.lines.push(lines.lines[0].clone());
    let mut pages = copy(1, 0, 2, 10);
    pages.fingerprints.push(11);
    let printed = copy(1, 0, 2, 99);
    let cases = [
        (tracking, Difference::TrackingId),
        (lines, Difference::LineCount),
        (pages, Difference::PageCount),
        (printed, Difference::Pages),
    ];
    for (second, want) in cases {
        let copies = [copy(1, 0, 1, 10), second];
        let orders = sort_out(&copies, &BTreeMap::new(), &Choices::default()).unwrap();
        assert_eq!(orders.repeats[0].difference, Some(want));
    }
}

#[test]
fn inputs_that_hold_the_same_orders_printing_the_same_are_found() {
    // Inputs 1 and 3 hold orders 1 and 2 in another order: a download printed again.
    let copies = [
        copy(1, 0, 1, 10),
        copy(1, 1, 2, 10),
        copy(2, 1, 1, 20),
        copy(3, 2, 1, 30),
        copy(2, 3, 1, 20),
        copy(1, 3, 2, 10),
    ];
    assert_eq!(same_inputs(&copies), [vec![1, 3]]);
}

#[test]
fn inputs_that_overlap_or_print_an_order_otherwise_are_not_the_same() {
    let overlap = [copy(1, 0, 1, 10), copy(2, 0, 2, 20), copy(2, 1, 1, 20)];
    assert!(same_inputs(&overlap).is_empty(), "input 0 holds more");
    let mut changed = copy(2, 1, 1, 20);
    changed.tracking_id = Some(TrackingId::new("JY0000000099"));
    let changed = [
        copy(1, 0, 1, 10),
        copy(2, 0, 2, 20),
        copy(1, 1, 2, 10),
        changed,
    ];
    assert!(
        same_inputs(&changed).is_empty(),
        "an order printed with another tracking ID is picked, not a reprint"
    );
}
