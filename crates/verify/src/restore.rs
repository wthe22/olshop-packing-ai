//! A restored group PDF (search.md, *A missing output*): checked as at the save against its live
//! batch in the date's files, V2 and V5, on the inputs its orders come from only.

use crate::date_files::DateFiles;
use crate::{About, Findings, MISSING, RestoreCheck, files};

pub(crate) fn check_restore(check: &RestoreCheck<'_>, date: &DateFiles, findings: &mut Findings) {
    let file = check.file;
    let live = date.live();
    let owner = live
        .values()
        .find(|batch| batch.groups.iter().any(|group| group.file == file));
    let Some(batch) = owner else {
        let text = format!("{file} is not an output PDF of a saved batch of this date");
        findings.error(MISSING, About::Batch, text);
        return;
    };
    let mut checked = batch.clone();
    checked.groups.retain(|group| group.file == file);
    let code = &checked.groups[0].code;
    checked.orders.retain(|order| &order.group == code);
    let orders = &checked.orders;
    checked
        .inputs
        .retain(|input| orders.iter().any(|order| order.pdf == input.pdf));
    let inputs = files::check_inputs(&checked, &[check.date_dir], findings);
    files::check_group_pdfs(
        &checked,
        &inputs,
        check.work_dir,
        files::GroupPdfs::Every,
        findings,
    );
}
