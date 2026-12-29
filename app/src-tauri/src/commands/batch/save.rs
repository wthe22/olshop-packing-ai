//! *Save batch* through `packing-batch` on the date the draft was read for: saved, the draft is
//! forgotten; stopped by the verifier, the draft stays for *Save anyway* or *Cancel*.

use packing_batch::{SaveOutcome, SaveProgress, SaveRequest, Saved, save};
use packing_engine::sorting::custom_rule_name;

use crate::commands::day::after_save;
use crate::{APP_VERSION, AppState};

use super::views::SaveResultView;

pub(super) fn save_draft(
    state: &AppState,
    save_anyway: bool,
    on_progress: &dyn Fn(SaveProgress),
) -> Result<SaveResultView, String> {
    let (batch, outcome) = state.with_draft(|open| {
        state.write_day(open.date, |day| {
            day.not_archived()?;
            let batch = open.draft.batch(day.files.day());
            // A plan changed for this batch is saved under its own name; the draft keeps the rule
            // it came from for *Save anyway* and the Sort rules screen.
            let from_rule = open.draft.rule_name.clone();
            if open.custom {
                open.draft.rule_name = custom_rule_name(batch);
            }
            let outcome = state.with_worker(|worker| {
                save(
                    &SaveRequest {
                        worker,
                        folder: &day.folder,
                        draft: &open.draft,
                        save_anyway,
                        app: APP_VERSION,
                        progress: on_progress,
                    },
                    &mut day.files,
                )
            });
            open.draft.rule_name = from_rule;
            let outcome = outcome?.map_err(|error| error.to_string())?;
            if let SaveOutcome::Saved(saved) = &outcome {
                day.outputs
                    .retain(|missing| missing.batch != saved.record.batch);
                state.summaries().refresh(day.files.day());
            }
            Ok((batch, outcome))
        })
    })?;
    Ok(match outcome {
        SaveOutcome::Saved(saved) => {
            state.clear_draft();
            let Saved {
                record,
                after_commit,
            } = *saved;
            SaveResultView {
                batch: record.batch,
                pdfs: record.outputs.iter().filter(|o| o.group.is_some()).count(),
                saved: true,
                errors: record.errors.iter().map(|f| f.text.clone()).collect(),
                warnings: Vec::new(),
                after_save: after_save(&after_commit),
            }
        }
        SaveOutcome::Findings(findings) => SaveResultView {
            batch,
            pdfs: 0,
            saved: false,
            errors: findings.error_texts(),
            warnings: findings.warning_texts(),
            after_save: Vec::new(),
        },
    })
}
