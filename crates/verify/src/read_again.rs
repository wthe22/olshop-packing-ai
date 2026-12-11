//! A date's labels read again (step 21): the records are what it fixes. V2, V3 and V4 check them
//! against the label PDFs; V5 against each group PDF still in the date folder, which stays as it
//! is. A group PDF deleted (Archive's *Output PDFs only*) is not looked for: it is written again
//! from the records when asked.

use std::collections::BTreeMap;

use crate::date_files::DateFiles;
use crate::record::Batch;
use crate::{Findings, ReadAgainCheck, files, ledger};

pub(crate) fn check_read_again(
    check: &ReadAgainCheck<'_>,
    new: &DateFiles,
    findings: &mut Findings,
) {
    let live: BTreeMap<u8, Batch> = new.live();
    for (number, batch) in &live {
        let mut others = live.clone();
        others.remove(number);
        let inputs = files::check_inputs(batch, &[check.date_dir], findings);
        ledger::check_ledger(batch, findings);
        ledger::check_orders(batch, &others, findings);
        files::check_group_pdfs(
            batch,
            &inputs,
            check.date_dir,
            files::GroupPdfs::Present,
            findings,
        );
    }
}
