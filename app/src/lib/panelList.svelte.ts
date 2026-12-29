// The side panel's list: the dates of the data folder, with the facts of its open months. Only an
// open month's dates are read, a month the first time it opens; at start, the current month's and
// the open date's (search.md › Reading the dates).

import * as panelData from "./api/panel";
import { Folds } from "./folds.svelte";
import { monthOf } from "./panel";

export class PanelList {
  view = $state<panelData.PanelView | null>(null);
  // Which months are open: a month the owner folded or unfolded stays so.
  readonly folds = new Folds();
  private asked = 0;

  // `days`: today, then the open date, whose months start open; `onError` takes a read that failed.
  constructor(
    private readonly days: () => string[],
    private readonly onError: (error: string) => void,
  ) {}

  // The list read again, after each change and when the window regains focus.
  // Today's month is read folded too: today's row stands over the months. Only the newest answer is shown.
  refresh = async () => {
    this.asked += 1;
    const { asked } = this;
    try {
      const starting = this.days().map(monthOf);
      const view = await panelData.panelDates([...new Set([starting[0], ...this.folds.openKeys(starting)])]);
      if (asked === this.asked) this.view = view;
    } catch (e) {
      this.onError(String(e));
    }
  };

  // A month folded or unfolded; unfolded, its dates are shown with their facts.
  toggle = async (month: { key: string; startsOpen: boolean }) => {
    this.folds.toggle(month);
    if (this.folds.isOpen(month)) await this.refresh();
  };
}
