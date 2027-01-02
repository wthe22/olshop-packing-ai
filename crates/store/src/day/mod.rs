//! A date as its six files hold it (files.md): the live batches with their marks and every input
//! stored in the date folder. Every decision is taken from it, and each change makes the next value
//! a commit writes.

mod batch_read;
mod checksum_toml;
mod contents_csv;
mod csv;
mod day_toml;
mod label_pages_csv;
pub(crate) mod numbered;
mod problems_toml;
mod read;
mod seal;
mod sort_rules;
mod summary_toml;
mod texts;
pub(crate) mod v3;

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use packing_engine::ids::{BatchId, PdfId};
use packing_engine::record::{BatchSaved, Datetime, InputPdf, Sha256, input_shops};

use crate::StoreError;

pub use checksum_toml::CHECKSUM_TOML_SCHEMA;
pub(crate) use checksum_toml::named as checksum_named;
pub use contents_csv::{ORDER_CONTENTS_CSV_SCHEMA, read_date_contents};
pub use day_toml::DAY_TOML_SCHEMA;
pub use label_pages_csv::LABEL_PAGES_CSV_SCHEMA;
pub use numbered::Numbered;
pub use problems_toml::{PROBLEM_TYPES, PROBLEMS_TOML_SCHEMA, VERIFIER_TYPES};
pub use read::{Damage, DateText, read_day, read_day_head};
pub(crate) use read::{data_files, is_newer, schema_of};
pub use seal::unseal;
pub(crate) use seal::{seal_holds, sealed};
pub use summary_toml::{
    BatchSummary, ContentSummary, CourierCount, GroupSummary, InputSummary, PageCount,
    SUMMARY_TOML_SCHEMA, ShopSummary, SummaryToml, read_date_summary, read_summary,
};
pub(crate) use texts::texts;

pub const DAY_TOML: &str = "day.toml";
pub const LABEL_PAGES_CSV: &str = "label-pages.csv";
pub const ORDER_CONTENTS_CSV: &str = "order-contents.csv";
pub const PROBLEMS_TOML: &str = "problems.toml";
pub const SUMMARY_TOML: &str = "summary.toml";
pub const CHECKSUM_TOML: &str = "checksum.toml";
/// The pages of a date of 4.0, taken out by the migration.
pub const PAGES_CSV: &str = "pages.csv";
/// The files of a date before 4.0, taken out by the migration.
pub const ORDERS_CSV: &str = "orders.csv";
pub const ORDER_CONTENTS_TOML: &str = "order-contents.toml";

/// Every file a date's records are, of this copy's format and before: none is an input or an output.
pub const RECORD_FILES: [&str; 9] = [
    LABEL_PAGES_CSV,
    ORDER_CONTENTS_CSV,
    PROBLEMS_TOML,
    SUMMARY_TOML,
    CHECKSUM_TOML,
    PAGES_CSV,
    ORDERS_CSV,
    ORDER_CONTENTS_TOML,
    DAY_TOML,
];

#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    pub date: Date,
    pub live: BTreeMap<BatchId, LiveBatch>,
    /// Every input stored in the date folder, live or not.
    pub inputs: BTreeMap<PdfId, InputPdf>,
    /// The shops of the orders written from each input, by name, as `day.toml` keeps them (an input
    /// with none has no entry). Kept up to date by every change of the live batches.
    pub input_shops: BTreeMap<PdfId, Vec<String>>,
    /// The next `OrderContentID`: the highest the date holds + 1.
    pub(crate) next_content: u16,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LiveBatch {
    pub saved: BatchSaved,
    /// Its sort rule's `RuleID`.
    pub rule_id: u16,
    /// The `OrderContentID` of each of `saved.contents`, in their order.
    pub content_ids: Vec<u16>,
    /// Its first save, and its newest (an amend).
    pub create_time: Datetime,
    pub modify_time: Datetime,
    /// The label groups whose **Print** opened the preview, each with the time it did.
    pub sent: BTreeMap<String, Datetime>,
    /// The label groups ticked as printed.
    pub printed: BTreeSet<String>,
}

impl Day {
    pub fn new(date: Date) -> Self {
        Self {
            date,
            live: BTreeMap::new(),
            inputs: BTreeMap::new(),
            input_shops: BTreeMap::new(),
            next_content: 1,
        }
    }

    /// No content ID below `next` is given again: a file that was not read named it.
    pub(crate) fn keep_content_ids_from(&mut self, next: u16) {
        self.next_content = self.next_content.max(next);
    }

    pub fn newest_live(&self) -> Option<BatchId> {
        self.live.keys().next_back().copied()
    }

    /// The number of a new batch: the highest live + 1.
    pub fn next_batch(&self) -> BatchId {
        self.newest_live().map_or(BatchId::FIRST, BatchId::next)
    }

    /// The number of an input not stored yet: the highest held + 1.
    pub fn next_pdf(&self) -> PdfId {
        self.inputs
            .keys()
            .next_back()
            .map_or(PdfId::FIRST, |pdf| pdf.next())
    }

    /// The input already numbered for this content, if any.
    pub fn pdf_of(&self, sha256: &Sha256) -> Option<PdfId> {
        self.inputs
            .values()
            .find(|input| input.sha256 == *sha256)
            .map(|input| input.pdf)
    }

    /// The batch saved as the next number, or `amends` the newest live batch, at `time`. An amend's
    /// earlier inputs that no other live batch uses leave the date first, so its inputs are numbered
    /// as if it were saved anew ([`Day::without`]). Its inputs join the date's; its sort rule and
    /// contents keep the IDs other live batches give them, and a new one gets the next.
    pub fn save_batch(
        &mut self,
        saved: BatchSaved,
        amends: bool,
        time: Datetime,
    ) -> Result<(), StoreError> {
        let due = if amends {
            self.newest_live()
        } else {
            Some(self.next_batch())
        };
        if due != Some(saved.batch) {
            let due = if amends {
                "the newest batch"
            } else {
                "the next number"
            };
            return Err(rejected(format!("batch {} is not {due}", saved.batch)));
        }
        let earlier = self.take_batch(saved.batch);
        for input in &saved.inputs {
            match self.inputs.get(&input.pdf) {
                Some(held) if held.sha256 != input.sha256 => {
                    return Err(rejected(format!(
                        "input PDF {} differs from the one saved",
                        input.pdf
                    )));
                }
                Some(_) => {
                    return Err(rejected(format!(
                        "input PDF {} is in another batch",
                        input.pdf
                    )));
                }
                None if self.pdf_of(&input.sha256).is_some() => {
                    return Err(rejected(format!(
                        "input PDF {} is already saved under another number",
                        input.pdf
                    )));
                }
                None => {
                    self.inputs.insert(input.pdf, input.clone());
                }
            }
        }
        let others = || self.live.values();
        let rule_id = others()
            .find(|live| live.saved.sort_rule == saved.sort_rule)
            .map_or_else(
                || others().map(|live| live.rule_id).max().unwrap_or(0) + 1,
                |live| live.rule_id,
            );
        let content_ids = self.content_ids(&saved, earlier.as_ref());
        let create_time = earlier.map_or_else(|| time.clone(), |earlier| earlier.create_time);
        self.live.insert(
            saved.batch,
            LiveBatch {
                saved,
                rule_id,
                content_ids,
                create_time,
                modify_time: time,
                sent: BTreeMap::new(),
                printed: BTreeSet::new(),
            },
        );
        self.refresh_input_shops();
        Ok(())
    }

    /// The shops of the live batches' orders, input by input: what `day.toml` keeps beside each input.
    pub(crate) fn refresh_input_shops(&mut self) {
        self.input_shops = input_shops(self.live.values().map(|live| &live.saved));
    }

    /// Each content of `saved` by its ID: the one a live batch, or `earlier` (the batch it replaces),
    /// gave the same content, else the next.
    fn content_ids(&mut self, saved: &BatchSaved, earlier: Option<&LiveBatch>) -> Vec<u16> {
        let mut ids = Vec::with_capacity(saved.contents.len());
        for content in &saved.contents {
            let held = self.live.values().chain(earlier).find_map(|live| {
                let at = live.saved.contents.iter().position(|c| c == content)?;
                Some(live.content_ids[at])
            });
            ids.push(held.unwrap_or_else(|| {
                self.next_content += 1;
                self.next_content - 1
            }));
        }
        ids
    }

    /// A live batch's orders read again from its stored inputs (step 21): its inputs, sort rule,
    /// outputs, times and marks stay.
    pub fn correct(&mut self, saved: BatchSaved) -> Result<(), StoreError> {
        let Some(earlier) = self.live.remove(&saved.batch) else {
            return Err(rejected(format!(
                "batch {} is no longer on this date",
                saved.batch
            )));
        };
        let same = earlier.saved.inputs == saved.inputs
            && earlier.saved.sort_rule == saved.sort_rule
            && earlier.saved.outputs == saved.outputs;
        if !same {
            let batch = saved.batch;
            self.live.insert(batch, earlier);
            return Err(rejected(format!(
                "batch {batch} corrected names other inputs, sort rule or outputs"
            )));
        }
        let content_ids = self.content_ids(&saved, Some(&earlier));
        self.live.insert(
            saved.batch,
            LiveBatch {
                saved,
                content_ids,
                ..earlier
            },
        );
        self.refresh_input_shops();
        Ok(())
    }

    /// The newest live batch reverted: it is gone from the date, and its inputs that no other live
    /// batch uses with it, so the next input takes the first number free.
    pub fn revert(&mut self, batch: BatchId) -> Result<LiveBatch, StoreError> {
        if self.newest_live() != Some(batch) {
            return Err(rejected(format!("batch {batch} is not the newest batch")));
        }
        let live = self.take_batch(batch).expect("the newest live batch");
        self.refresh_input_shops();
        Ok(live)
    }

    /// The date as it would be without `batch`: how an amend of it numbers its inputs.
    pub fn without(&self, batch: BatchId) -> Day {
        let mut day = self.clone();
        day.take_batch(batch);
        day.refresh_input_shops();
        day
    }

    /// `batch` taken out of the live batches, with each of its inputs no other live batch uses.
    fn take_batch(&mut self, batch: BatchId) -> Option<LiveBatch> {
        let live = self.live.remove(&batch)?;
        for input in &live.saved.inputs {
            let used = self
                .live
                .values()
                .any(|other| other.saved.inputs.iter().any(|held| held.pdf == input.pdf));
            if !used {
                self.inputs.remove(&input.pdf);
            }
        }
        Some(live)
    }

    /// A label group's *Sent* mark: the time its **Print** opened the preview, or none.
    pub fn set_sent(
        &mut self,
        batch: BatchId,
        group: &str,
        time: Option<Datetime>,
    ) -> Result<(), StoreError> {
        let live = self.group_batch(batch, group)?;
        match time {
            Some(time) => live.sent.insert(group.to_string(), time),
            None => live.sent.remove(group),
        };
        Ok(())
    }

    /// A label group's printed tick.
    pub fn set_printed(
        &mut self,
        batch: BatchId,
        group: &str,
        printed: bool,
    ) -> Result<(), StoreError> {
        let live = self.group_batch(batch, group)?;
        if printed {
            live.printed.insert(group.to_string());
        } else {
            live.printed.remove(group);
        }
        Ok(())
    }

    /// The live batch that has label group `group`.
    fn group_batch(&mut self, batch: BatchId, group: &str) -> Result<&mut LiveBatch, StoreError> {
        let live = self
            .live
            .get_mut(&batch)
            .ok_or_else(|| rejected(format!("batch {batch} is no longer on this date")))?;
        if !live
            .saved
            .outputs
            .iter()
            .any(|output| output.group.as_deref() == Some(group))
        {
            return Err(rejected(format!(
                "batch {batch} has no label group {group}"
            )));
        }
        Ok(live)
    }
}

impl LiveBatch {
    /// The file names of its output PDFs: the group PDFs in group order. A summary PDF an older save
    /// wrote is not one: the summary is made from the records.
    pub fn output_files(&self) -> Vec<String> {
        self.saved
            .outputs
            .iter()
            .filter(|output| output.group.is_some())
            .map(|output| output.file.clone())
            .collect()
    }
}

fn rejected(text: String) -> StoreError {
    StoreError::Rejected(text)
}
