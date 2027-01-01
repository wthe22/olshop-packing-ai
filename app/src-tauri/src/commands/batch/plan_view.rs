//! The Sort screen (03-plan.md, steps 9 and 10): the draft's groups as rows with their orders,
//! order contents and file names, and the one change made for this batch only: a group unticked.
//! Every change sorts the whole batch again.

use packing_engine::ids::BatchId;
use packing_engine::sorting::{PlanGroup, REST_CODE, SortedGroup, custom_rule_name, plan_of};
use packing_engine::workflows::Workflows;
use packing_store::{DateFolder, Day};

use crate::commands::content_run::ContentRun;
use crate::commands::reminders;
use crate::{AppState, OpenDraft, PlanEntry};

use super::views::{PlanEdit, PlanReminder, PlanRow, PlanRowKind, PlanView};

/// The plan of the open draft as it now is, on its date.
pub(super) fn plan_now(
    state: &AppState,
    open: &OpenDraft,
    workflows: &Workflows,
) -> Result<PlanView, String> {
    state.with_data(|data| {
        let day = data.open_day(open.date)?;
        Ok(plan_view(open, &day.folder, day.files.day(), workflows))
    })
}

pub(super) fn plan_view(
    open: &OpenDraft,
    folder: &DateFolder,
    day: &Day,
    workflows: &Workflows,
) -> PlanView {
    let draft = &open.draft;
    let batch = draft.batch(day);
    let sorted = draft.sorted(batch);
    let entries = &open.entries;
    let movable = movable(entries);
    let mut taken = sorted.groups.iter().peekable();
    let mut rows: Vec<PlanRow> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let group = if entry.skipped {
            None
        } else {
            taken.next_if(|group| group.code == entry.group.code)
        };
        let kind = if index < movable {
            PlanRowKind::Entry { index }
        } else {
            PlanRowKind::Rest { index }
        };
        let mut row = row(open, kind, &entry.group, group);
        row.skipped = entry.skipped;
        rows.push(row);
    }
    if let Some(rest) = taken.find(|group| group.code == REST_CODE) {
        let generated = PlanGroup {
            code: rest.code.clone(),
            name: rest.name.clone(),
            filter: None,
            file_name: None,
            label_order: None,
        };
        rows.push(row(open, PlanRowKind::Generated, &generated, Some(rest)));
    }
    mark_duplicates(&mut rows);
    PlanView {
        reminders: reminders_of(open, folder, batch, &sorted.groups),
        has_duplicate_names: rows.iter().any(|row| row.duplicate_of.is_some()),
        rows,
        no_groups: entries.len() == 1 && entries[0].group.filter.is_none(),
        sort_rule: match open.custom {
            true => custom_rule_name(batch),
            false => draft.rule_name.clone(),
        },
        rules: workflows
            .sort_rules
            .iter()
            .filter(|rule| rule.enabled)
            .map(|rule| rule.name.clone())
            .collect(),
    }
}

/// The reminders for the batch's date whose orders it prints, in printing order, each with its group.
fn reminders_of(
    open: &OpenDraft,
    folder: &DateFolder,
    batch: BatchId,
    groups: &[SortedGroup],
) -> Vec<PlanReminder> {
    let kept = reminders::kept(folder.data_dir(), folder.date());
    if kept.is_empty() {
        return Vec::new();
    }
    (groups.iter())
        .flat_map(|group| (group.contents.iter()).map(move |block| (group, block)))
        .flat_map(|(group, block)| (block.orders.iter()).map(move |&at| (group, at)))
        .flat_map(|(group, at)| {
            let copy = &open.draft.copies[at];
            (kept.iter().filter(move |one| copy.is_of(&one.order_id))).map(move |one| (group, one))
        })
        .map(|(group, one)| PlanReminder {
            order_id: one.order_id.to_string(),
            group: format!("{batch}-{}", group.code),
            notes: one.notes.clone(),
        })
        .collect()
}

/// The groups before the rest: all but a last one without a filter, which takes the rest.
fn movable(entries: &[PlanEntry]) -> usize {
    match entries.last() {
        Some(last) if last.group.filter.is_none() => entries.len() - 1,
        _ => entries.len(),
    }
}

fn row(
    open: &OpenDraft,
    kind: PlanRowKind,
    group: &PlanGroup,
    sorted: Option<&SortedGroup>,
) -> PlanRow {
    let copies = &open.draft.copies;
    let runs: Vec<ContentRun> = sorted
        .map(|sorted| {
            sorted
                .contents
                .iter()
                .map(|block| {
                    ContentRun::new(&block.content, block.orders.len(), &open.draft.separators)
                })
                .collect()
        })
        .unwrap_or_default();
    let pages = sorted.map_or(0, |sorted| {
        sorted
            .contents
            .iter()
            .flat_map(|block| &block.orders)
            .map(|&at| usize::from(copies[at].page_end - copies[at].page_start) + 1)
            .sum()
    });
    PlanRow {
        kind,
        code: group.code.clone(),
        name: group.name.clone(),
        orders: sorted.map_or(0, SortedGroup::order_count),
        runs,
        pages,
        file_name: sorted.map_or_else(String::new, |sorted| sorted.file.clone()),
        skipped: false,
        duplicate_of: None,
    }
}

/// A row whose file has the name of an earlier row's file (upper and lower case the same).
fn mark_duplicates(rows: &mut [PlanRow]) {
    for at in 0..rows.len() {
        if rows[at].file_name.is_empty() {
            continue;
        }
        let name = rows[at].file_name.to_lowercase();
        rows[at].duplicate_of = rows[..at]
            .iter()
            .find(|earlier| earlier.file_name.to_lowercase() == name)
            .map(|earlier| earlier.code.clone());
    }
}

/// Apply the edits in order, then sort by the plan they leave. An edit that names no group stops
/// with its message and the plan as before.
pub(super) fn apply_edits(open: &mut OpenDraft, edits: &[PlanEdit]) -> Result<(), String> {
    let mut entries = open.entries.clone();
    let mut custom = open.custom;
    for edit in edits {
        match edit {
            PlanEdit::SetSkipped { index, skipped } => {
                let entry = entry(&mut entries, *index)?;
                custom |= entry.skipped != *skipped;
                entry.skipped = *skipped;
            }
        }
    }
    open.entries = entries;
    open.custom = custom;
    open.apply_plan();
    Ok(())
}

/// Another sort rule chosen on the Plan screen: the plan built again from it, the changes made for
/// this batch gone.
pub(super) fn choose_rule(
    open: &mut OpenDraft,
    workflows: &Workflows,
    name: &str,
) -> Result<(), String> {
    let rule = workflows
        .sort_rules
        .iter()
        .find(|rule| rule.enabled && rule.name == name)
        .ok_or_else(|| {
            format!("The sort rule \"{name}\" is disabled or deleted. Pick another sort rule.")
        })?;
    open.draft.rule_name = rule.name.clone();
    let plan = plan_of(rule);
    open.entries = entries_of(&plan.groups);
    open.draft.plan.label_order = plan.label_order;
    open.custom = false;
    open.apply_plan();
    Ok(())
}

fn entry(entries: &mut [PlanEntry], index: usize) -> Result<&mut PlanEntry, String> {
    entries
        .get_mut(index)
        .ok_or_else(|| format!("The plan has no group {}.", index + 1))
}

/// The plan's groups as the draft first sorts by them.
pub(super) fn entries_of(sorted_plan: &[PlanGroup]) -> Vec<PlanEntry> {
    sorted_plan
        .iter()
        .map(|group| PlanEntry {
            group: group.clone(),
            skipped: false,
        })
        .collect()
}
