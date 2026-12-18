//! A date after Check data's Fix: the records are what it fixes. V2, V3 and V4 check each live
//! batch against the input PDFs; V5 against each group PDF still in the date folder, which stays as
//! it is. A group PDF deleted (Archive's *Output PDFs only*) is not looked for: it is written again
//! from the records when asked. A finding is noted on its batch; it does not stop the Fix.

use std::collections::BTreeMap;

use crate::date_files::DateFiles;
use crate::record::Batch;
use crate::{Findings, FixCheck, files, ledger};

pub(crate) fn check_fix(check: &FixCheck<'_>, new: &DateFiles) -> Vec<(u8, Findings)> {
    let live: BTreeMap<u8, Batch> = new.live();
    let mut found = Vec::new();
    for (number, batch) in &live {
        let mut findings = Findings::default();
        let mut others = live.clone();
        others.remove(number);
        let inputs = files::check_inputs(batch, &[check.date_dir], &mut findings);
        ledger::check_ledger(batch, &mut findings);
        ledger::check_orders(batch, &others, &mut findings);
        files::check_group_pdfs(
            batch,
            &inputs,
            check.date_dir,
            files::GroupPdfs::Present,
            &mut findings,
        );
        found.push((*number, findings));
    }
    found
}
