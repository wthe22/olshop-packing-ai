// The Reminders page's state (ui/reminders.md): its lines as the back end gives them, the two boxes of
// **Add**, the lines open for editing, and the orders being looked for. After each change the Day and
// Sort screens under the page show the reminders again.

import * as api from "./api/reminders";
import { nextSort, type Sort } from "./api/summary";
import { confirmBox } from "./confirm.svelte";
import { FIRST_ORDER, ordered, type ReminderKey } from "./reminderOrder";
import type { Shell } from "./shell.svelte";
import { texts } from "../texts";

// Whether two Order IDs name one order, as the back end compares them.
const sameOrder = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

type Under = Pick<Shell, "refreshOverview" | "refreshPlan">;

export class RemindersState {
  // `null` until they are read.
  rows = $state<api.Reminder[] | null>(null);
  orderId = $state("");
  notes = $state("");
  // By their Order ID, as the two below.
  editing = $state<string[]>([]);
  looking = $state<string[]>([]);
  error = $state<string | null>(null);
  sort = $state<Sort<ReminderKey>>(FIRST_ORDER);
  shown = $derived(ordered(this.rows ?? [], this.sort));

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

  // A head clicked: the oldest made first, the ones not found first, or the Order IDs from the lowest.
  sortBy = (key: ReminderKey) => {
    this.sort = nextSort(this.sort, key, ["label"]);
  };

  // The reminders changed: the screens under the page follow.
  private changed = () => {
    void this.shell.refreshOverview();
    void this.shell.refreshPlan();
  };

  // **Add**. The boxes are empty for the next one at once; a refusal puts the words back. An order
  // listed already is said and opens its line, and the boxes stay as typed.
  add = async () => {
    const [id, notes] = [this.orderId.trim(), this.notes];
    if (id === "") return;
    this.error = null;
    const listed = this.rows?.find((row) => sameOrder(row.order_id, id));
    if (listed) {
      this.error = texts.reminders.listed(listed.order_id);
      this.edit(listed.order_id);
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

  edit = (orderId: string) => {
    if (!this.editing.includes(orderId)) this.editing = [...this.editing, orderId];
  };

  // The line closes, and what was said of it goes.
  cancel = (orderId: string) => {
    this.error = null;
    this.editing = this.editing.filter((id) => id !== orderId);
  };

  // **Save** of the line `was`. Resolves to why it was refused, for the line, or `null` when it was
  // written.
  save = async (was: string, orderId: string, notes: string): Promise<string | null> => {
    try {
      await this.show(() => api.reminderEdit(was, orderId, notes));
    } catch (e) {
      return String(e);
    }
    this.cancel(was);
    this.changed();
    if (!sameOrder(was, orderId)) void this.look([orderId.trim()]);
    return null;
  };

  remove = async (orderId: string) => {
    if (!(await confirmBox.ask(texts.reminders.askDelete(orderId)))) return;
    this.error = null;
    try {
      await this.show(() => api.reminderDelete(orderId));
    } catch (e) {
      this.error = String(e);
      return;
    }
    this.changed();
  };
}
