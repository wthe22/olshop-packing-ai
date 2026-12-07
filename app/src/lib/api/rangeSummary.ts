import { Channel, invoke } from "@tauri-apps/api/core";
import type { DateRange } from "../searchRange";
import type { Progress } from "./progress";
import type { SummaryOrder, SummaryView } from "./summary";

// What the Summary page asks for: the dates (`null`: every date) and the account (`null`: every
// account).
export interface RangeChoice {
  range: DateRange | null;
  account: string | null;
}

// The summary of several dates as the page shows it: its parts, the first and the last date it
// covers, and the accounts with an order on them, whichever account it is of.
export interface RangeView {
  view: SummaryView;
  from: string;
  to: string;
  accounts: string[];
}

// The summary of `choice` in `order`, its dates read one at a time with their progress on
// `onProgress`; `null` when **Cancel**, or a newer summary, stopped it. The summary read last is
// kept while the page is open, so a sort reads no date again.
export function rangeSummaryView(
  choice: RangeChoice,
  order: SummaryOrder,
  onProgress: (progress: Progress) => void,
): Promise<RangeView | null> {
  const progress = new Channel<Progress>();
  progress.onmessage = onProgress;
  return invoke("range_summary_view", { choice, order, progress });
}

export const rangeSummaryCancel = (): Promise<void> => invoke("range_summary_cancel");

// The page closed: the summary kept is dropped.
export const rangeSummaryClose = (): Promise<void> => invoke("range_summary_close");

// **Save to PDF**: that summary saved at `path`, never in the data folder.
export const saveRangeSummaryPdf = (choice: RangeChoice, order: SummaryOrder, path: string): Promise<void> =>
  invoke("save_range_summary_pdf", { choice, order, path });
