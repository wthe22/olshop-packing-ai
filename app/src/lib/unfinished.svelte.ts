// The changes that did not finish, told of at start before anything else and at once after an error
// (start.md, *A change that did not finish*). **View** opens the screen the change was started from and
// asks there whether to try again; one that is saved already is finished without a question; one Packing
// cannot have left so goes to Check data. When none is left, the start goes on.
import * as start from "./api/start";
import { confirmBox } from "./confirm.svelte";
import { access } from "./readOnly.svelte";
import { startTexts } from "../startTexts";

const words = startTexts.unfinished;

// What the changes need of the shell: where an error is told, the start to go on with, read-only begun and
// ended, and the screens an operation belongs to.
export interface UnfinishedHost {
  error: string | null;
  continueStart: () => Promise<void>;
  openReadOnly: () => Promise<void>;
  leaveReadOnly: () => Promise<start.UnfinishedChange[]>;
  // The screen the change was started from; false when it cannot be built again.
  openInterrupted: (change: start.UnfinishedChange) => Promise<boolean>;
  // **Save batch**, pressed for the owner on the Sort screen that is open.
  saveAgain: () => void;
  showDate: (date: string) => void;
  showCheckData: (date: string) => void;
  showSaved: (message: string) => void;
  waitFor: <T>(text: string, job: () => Promise<T>) => Promise<T | null>;
}

export const isSave = (change: start.UnfinishedChange) => ["save", "amend"].includes(change.operation ?? "");

export class UnfinishedChanges {
  list = $state<start.UnfinishedChange[]>([]);
  busy = $state(false);
  // The change's own screen is open, its question over it.
  viewing = $state(false);

  constructor(private host: UnfinishedHost) {
    access.onView = () => void this.viewLeft();
  }

  // The change told of; none when all are answered, or left by **Open in Read-only**.
  get current(): start.UnfinishedChange | null {
    return access.unfinished.length > 0 ? null : (this.list[0] ?? null);
  }

  // Whether the card shows.
  get asking(): boolean {
    return this.current !== null && !this.viewing;
  }

  // The change that Check data asks about: Packing did not leave it so.
  get tampered(): start.UnfinishedChange | null {
    return this.list.find((change) => change.state === "tampered") ?? null;
  }

  // The changes found as the data folder opened; those saved already are finished at once.
  set = async (list: start.UnfinishedChange[] | undefined) => {
    access.unfinished = [];
    this.list = list ?? [];
    await this.finishSaved();
  };

  // **Open in Read-only**: every change is left, its date named on every screen until **View**.
  leaveAll = () => {
    access.unfinished = [...new Set(this.list.map((change) => change.date))];
  };

  // After an error: an operation it left unfinished is told of at once.
  look = async () => {
    if (access.readOnly || this.busy || this.list.length > 0) return;
    try {
      const found = await start.unfinishedChanges();
      if (!this.busy && found.length > 0) this.list = found;
    } catch {
      // The error looked after is shown already; the next start tells of it.
    }
  };

  // Each change that is saved, its files moved in. One that a program holds a file of stays, with why.
  private finishSaved = async () => {
    for (let change = this.list[0]; change?.state === "saved"; change = this.list[0]) {
      try {
        await this.carryOut(change);
      } catch (e) {
        this.host.error = String(e);
        return;
      }
      if (this.list[0]?.name === change.name) return;
    }
  };

  // **View**.
  view = () =>
    this.run(async (change) => {
      if (change.state === "saved") return this.finishSaved();
      this.viewing = change.operation !== "migrate";
      try {
        if (!(await this.host.openInterrupted(change))) {
          this.list = this.list.map((one) => (one === change ? { ...one, state: "nothing_changed" } : one));
          return;
        }
        const again = await confirmBox.ask(words.askAgain(change));
        await (again ? this.again(change) : this.cancel(change));
      } finally {
        this.viewing = false;
      }
    });

  // **View** on the line of a change left by **Open in Read-only**.
  private viewLeft = async () => {
    const [change] = this.list;
    if (change?.state === "tampered") return this.host.showCheckData(change.date);
    access.unfinished = [];
    // Nothing to view of one that changed nothing: its card says so.
    if (change?.state !== "nothing_changed") await this.view();
  };

  // **Yes**: a save is pressed again on its Sort screen; any other operation is carried out again.
  private again = async (change: start.UnfinishedChange) => {
    if (isSave(change)) {
      await this.cancel(change);
      this.host.saveAgain();
      return;
    }
    await this.host.waitFor(words.running, () => this.carryOut(change));
  };

  // **No**: its date is as it was before, and the screen stays.
  private cancel = async (change: start.UnfinishedChange) => {
    this.list = await start.discardUnfinished(change.name);
  };

  private carryOut = async (change: start.UnfinishedChange) => {
    const result = await start.resumeUnfinished(change.name);
    this.list = result.unfinished;
    const found = [...result.errors, ...result.warnings];
    if (found.length > 0) {
      this.host.error = words.notPassed(found);
      return;
    }
    const notes = [...result.after_save];
    if (result.left_out.length > 0) notes.unshift(words.leftOut(result.left_out.length));
    if (notes.length > 0) this.host.error = notes.join(" ");
    if (change.operation !== "migrate") this.host.showDate(change.date);
    this.host.showSaved(words.done(change));
    if (change.operation === "fix") this.host.showCheckData(change.date);
  };

  // **OK** on a change that changed nothing: what is left of it goes.
  dismiss = () => this.run(this.cancel);

  // **Check Data**: the date is checked as it is now, Read-only until the owner answers there.
  check = async () => {
    const change = this.current;
    if (!change || this.busy) return;
    if (!access.readOnly) await this.host.openReadOnly();
    else this.leaveAll();
    if (access.readOnly) this.host.showCheckData(change.date);
  };

  // **Discard** on Check data: what the change left goes, and the date is checked again.
  discardTampered = async () => {
    const change = this.tampered;
    if (!change || this.busy) return;
    this.busy = true;
    try {
      if (access.readOnly) this.list = await this.host.leaveReadOnly();
      if (this.list.some(({ name }) => name === change.name)) await this.cancel(change);
      access.unfinished = [];
      if (this.current === null) await this.host.continueStart();
      this.host.showDate(change.date);
      this.host.showCheckData(change.date);
    } catch (e) {
      this.host.error = String(e);
    }
    this.busy = false;
  };

  private run = async (step: (change: start.UnfinishedChange) => Promise<void>) => {
    const told = this.current;
    if (!told || this.busy) return;
    this.busy = true;
    this.host.error = null;
    try {
      if (access.readOnly) this.list = await this.host.leaveReadOnly();
      // Another copy of Packing may have finished it meanwhile.
      const change = this.list.find(({ name }) => name === told.name);
      if (change) await step(change);
      if (this.current === null) await this.host.continueStart();
    } catch (e) {
      this.host.error = String(e);
    }
    this.busy = false;
  };
}
