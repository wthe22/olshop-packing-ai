// The Reminders page's state (ui/reminders.md): its lines as the back end gives them, the two boxes of
// **Add**, and the orders being looked for. After each change the Day and
// Sort screens under the page show the reminders again.

import * as api from "./api/reminders";
import { nextSort, type Sort } from "./api/summary";
import { confirmBox } from "./confirm.svelte";
import { FIRST_ORDER, ordered, type ReminderKey } from "./reminderOrder";
import type { Shell } from "./shell.svelte";
import { texts } from "../texts";

// Whether two Order IDs name one order, as the back end compares them.
const sameOrder = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

type Under = Pick<Shell, "refreshOverview"> & { batch: Pick<Shell["batch"], "refreshPlan"> };

export class RemindersState {
  // `null` until they are read.
  rows = $state<api.Reminder[] | null>(null);
  orderId = $state("");
  notes = $state("");
  // The order **Add** found listed already: its notes get the cursor. A new object each time.
  listed = $state.raw<{ orderId: string } | null>(null);
  // By their Order ID.
  looking = $state<string[]>([]);
  error = $state<string | null>(null);
  sort = $state<Sort<ReminderKey>>(FIRST_ORDER);
  shown = $derived(ordered(this.rows ?? [], this.sort));
  // The ticked lines, by their Order ID.
  private ticked = $state<string[]>([]);
  // The last tick clicked, where Shift starts from.
  private anchor: string | null = null;
  // The ticked lines still listed, in the list's order.
  chosen = $derived(this.shown.map((row) => row.order_id).filter((id) => this.ticked.includes(id)));
  // What stands under the boxes: that an order is listed already, while it is still in the box.
  said = $derived(
    this.listed && sameOrder(this.listed.orderId, this.orderId)
      ? texts.reminders.listed(this.listed.orderId)
      : this.error,
  );

  private readonly shell: Under;
  private running = 0;
  private overlapped = false;

  constructor(shell: Under) {
    this.shell = shell;
  }

  load = async () => {
    try {
      await this.show(api.remindersList);
    } catch (e) {
      this.error = String(e);
    }
    const lost = (this.rows ?? []).filter((row) => row.place.kind === "not_there");
    if (lost.length > 0) await this.look(lost.map((row) => row.order_id));
  };

  // Show the lines `job` answers. The answers of several at once come in any order, so the last of them
  // reads the lines again.
  private show = async (job: () => Promise<api.Reminder[]>) => {
    this.overlapped ||= this.running > 0;
    this.running += 1;
    try {
      this.rows = await job();
    } finally {
      this.running -= 1;
      if (this.running === 0 && this.overlapped) {
        this.overlapped = false;
        this.rows = await api.remindersList();
      }
    }
  };

  // Look for orders on their dates; each line's place is empty meanwhile.
  private look = async (orderIds: string[]) => {
    this.looking = [...this.looking, ...orderIds];
    try {
      await this.show(() => api.remindersLook(orderIds));
    } catch (e) {
      this.error = String(e);
    }
    this.looking = this.looking.filter((id) => !orderIds.includes(id));
  };

  isLooking = (row: api.Reminder): boolean =>
    row.place.kind === "not_there" || this.looking.some((id) => sameOrder(id, row.order_id));

  isNotFound = (row: api.Reminder): boolean => row.place.kind === "not_found" && !this.isLooking(row);

  isNotPrinted = (row: api.Reminder): boolean =>
    row.place.kind === "found" && row.place.order?.printed === false && !this.isLooking(row);

  // Not found, and its last date has passed: no save marks it any more.
  isStopped = (row: api.Reminder, today: string): boolean =>
    this.isNotFound(row) && row.until !== null && row.until < today;

  isTicked = (orderId: string): boolean => this.ticked.includes(orderId);

  // A click on a line's tick; with Shift, every line between the last click and this one is ticked.
  tick = (orderId: string, shift: boolean) => {
    const ids = this.shown.map((row) => row.order_id);
    const from = this.anchor === null ? -1 : ids.indexOf(this.anchor);
    if (shift && from >= 0) {
      const to = ids.indexOf(orderId);
      this.ticked = [...new Set([...this.ticked, ...ids.slice(Math.min(from, to), Math.max(from, to) + 1)])];
      return;
    }
    this.ticked = this.isTicked(orderId) ? this.ticked.filter((id) => id !== orderId) : [...this.ticked, orderId];
    this.anchor = orderId;
  };

  // The head's tick: every line, or none when all are.
  tickAll = () => {
    this.ticked = this.chosen.length === this.shown.length ? [] : this.shown.map((row) => row.order_id);
  };

  // A head clicked: the oldest made first, the ones not found first, or the Order IDs from the lowest.
  sortBy = (key: ReminderKey) => {
    this.sort = nextSort(this.sort, key, ["found"]);
  };

  // The reminders changed: the screens under the page follow.
  private changed = () => {
    void this.shell.refreshOverview();
    void this.shell.batch.refreshPlan();
  };

  // **Add**. The boxes are empty for the next one at once; a refusal puts the words back. An order
  // listed already is said, and the boxes stay as typed.
  add = async () => {
    const [id, notes] = [this.orderId.trim(), this.notes];
    if (id === "") return;
    this.error = null;
    const listed = this.rows?.find((row) => sameOrder(row.order_id, id));
    if (listed) {
      this.listed = { orderId: listed.order_id };
      return;
    }
    [this.orderId, this.notes] = ["", ""];
    try {
      await this.show(() => api.reminderAdd(id, notes));
    } catch (e) {
      [this.orderId, this.notes] = [id, notes];
      this.error = String(e);
      return;
    }
    this.changed();
    await this.look([id]);
  };

  // The notes typed in a line; when they were not written, the line keeps them as typed.
  setNotes = async (orderId: string, notes: string) => {
    this.error = null;
    try {
      await this.show(() => api.reminderSetNotes(orderId, notes));
    } catch (e) {
      this.error = String(e);
      return;
    }
    this.changed();
  };

  // **Delete**, of one line or of the ticked ones: asked once.
  remove = async (orderIds: string[]) => {
    const words = texts.reminders;
    const question = orderIds.length === 1 ? words.askDelete(orderIds[0]) : words.askDeleteMany(orderIds.length);
    if (!(await confirmBox.ask(question))) return;
    this.error = null;
    try {
      await this.show(() => api.reminderDelete(orderIds));
      this.ticked = this.ticked.filter((id) => !orderIds.includes(id));
    } catch (e) {
      this.error = String(e);
      return;
    }
    this.changed();
  };
}
