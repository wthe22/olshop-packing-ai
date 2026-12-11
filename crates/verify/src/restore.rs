//! A restored output (reprint.md, *Restore*): checked as at the save against its live batch in the
//! date's files — V2 and V5 for a group PDF, V6 for the summary PDF.

use crate::date_files::DateFiles;
use crate::{Findings, RestoreCheck, files, summary};

pub(crate) fn check_restore(check: &RestoreCheck<'_>, date: &DateFiles, findings: &mut Findings) {
    let file = check.file;
    let live = date.live();
    let owner = live.values().find(|batch| {
        batch.summary_pdf == file || batch.groups.iter().any(|group| group.file == file)
    });
    let Some(batch) = owner else {
        findings.error(format!("{file} is not an output of a live batch"));
        return;
    };
    if batch.summary_pdf == file {
        summary::check_summary(batch, check.partial_dir, findings);
        return;
    }
    let mut checked = batch.clone();
    checked.groups.retain(|group| group.file == file);
    let code = &checked.groups[0].code;
    checked.orders.retain(|order| &order.group == code);
    let inputs = files::check_inputs(&checked, check.date_dir, findings);
    files::check_group_pdfs(
        &checked,
        &inputs,
        check.partial_dir,
        files::GroupPdfs::Every,
        findings,
    );
}
