//! A change left unfinished, asked about at start (save.md, *A change that did not finish*):
//! resumed from its `operation.toml` with its PDFs made again and checked, or discarded.

use std::fs;

use packing_batch::{ResumeRequest, Resumed, discard, resume};
use packing_store::{Check, MakePdf, Operation, OperationKind, PdfSource, input_name, unfinished};

use super::*;

/// Batch 1 saved, its group PDF deleted, and a *make again* of it begun and left as a stop leaves
/// it, its pages first passed to `change`: the change's name in `working/`.
fn left_make_again(day: &mut Day, change: impl Fn(&mut Vec<[u32; 2]>)) -> String {
    let draft = day.read_inputs().unwrap();
    let record = saved(day.save(&draft, false)).record;
    fs::remove_file(day.output(GROUP_FILE)).unwrap();
    let group = record
        .outputs
        .iter()
        .find(|output| output.file == GROUP_FILE)
        .and_then(|output| output.group.clone())
        .unwrap();
    let at = |pdf| {
        record
            .inputs
            .iter()
            .position(|input| input.pdf == pdf)
            .unwrap() as u32
    };
    let mut pages: Vec<[u32; 2]> = record
        .orders
        .iter()
        .filter(|order| order.group == group)
        .flat_map(|order| {
            let input = at(order.pdf);
            (order.page_start..=order.page_end).map(move |page| [input, u32::from(page) - 1])
        })
        .collect();
    change(&mut pages);
    let sources = record
        .inputs
        .iter()
        .map(|input| PdfSource {
            date: day.folder.date(),
            file: input_name(record.batch, input.pdf, &input.sha256),
        })
        .collect();
    let mut operation = Operation::new(OperationKind::MakeAgain, day.files.day());
    operation.file = Some(GROUP_FILE.into());
    operation.remove = vec![GROUP_FILE.into()];
    operation.check = Check::Restore {
        file: GROUP_FILE.into(),
    };
    operation.make = vec![MakePdf {
        file: GROUP_FILE.into(),
        pages,
        sources,
    }];
    day.files.begin(operation).unwrap();
    let left = unfinished(day.folder.data_dir()).unwrap();
    assert_eq!(left.len(), 1);
    assert!(left[0].resume.is_ok() && !left[0].switched);
    left[0].name.clone()
}

fn resume_of(day: &Day, name: &str) -> Resumed {
    resume(&ResumeRequest {
        worker: Some(&day.worker),
        data_dir: day.folder.data_dir(),
        name,
        save_anyway: false,
        progress: &|_| {},
    })
    .unwrap()
}

#[test]
fn a_change_left_unfinished_is_resumed_from_its_operation() {
    let Some(mut day) = day("resume-make-again") else {
        return skipped();
    };
    let name = left_make_again(&mut day, |_| {});
    match resume_of(&day, &name) {
        Resumed::Done {
            after_commit,
            left_out,
        } => assert!(after_commit.is_empty() && left_out.is_empty()),
        Resumed::Findings(findings) => panic!("the verifier found {findings:?}"),
    }
    assert!(day.output(GROUP_FILE).is_file());
    assert!(no_change_left(&day.folder));
    let opened = open_date(&day.folder).unwrap();
    assert!(opened.outputs.is_empty(), "{:?}", opened.outputs);
}

#[test]
fn a_resume_whose_check_finds_something_waits_and_is_discarded() {
    let Some(mut day) = day("resume-findings") else {
        return skipped();
    };
    let name = left_make_again(&mut day, |pages| {
        pages.pop();
    });
    match resume_of(&day, &name) {
        Resumed::Findings(findings) => assert!(!findings.errors.is_empty(), "{findings:?}"),
        other => panic!("a page missing must be found: {other:?}"),
    }
    assert!(!no_change_left(&day.folder), "it waits for the answer");
    assert!(!day.output(GROUP_FILE).exists());
    discard(day.folder.data_dir(), &name).unwrap();
    assert!(no_change_left(&day.folder));
    assert!(!day.output(GROUP_FILE).exists(), "the date as it was");
}
