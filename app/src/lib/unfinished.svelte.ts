// The changes that did not finish, asked about at start before anything else and at once after an error
// (start.md, *A change that did not finish*): the first one's card, **Resume Operation** or **Discard**.
// A resume runs over the screen of its date, as the save did, and what its check found shows there. When
// none is left, the start goes on.
import * as start from "./api/start";
import type { SaveProgress } from "./api/batch";
import { access } from "./readOnly.svelte";
import type { Findings } from "./saveCheck";
import { startTexts } from "../startTexts";

// What the card needs of the shell: where an error is told, the start to go on with, read-only ended,
// and the screens an operation belongs to.
export interface UnfinishedHost {
  error: string | null;
  continueStart: () => Promise<void>;
  leaveReadOnly: () => Promise<start.UnfinishedChange[]>;
  showDate: (date: string) => void;
  showCheckData: (date: string) => void;
  showSaved: (message: string) => void;
}

export class UnfinishedChanges {
  list = $state<start.UnfinishedChange[]>([]);
  busy = $state(false);
  // A resume is running, and its last step.
  resuming = $state(false);
  progress = $state<SaveProgress | null>(null);
  // The check's findings of the first change's resume: it waits for the answer.
  findings = $state<Findings | null>(null);

  constructor(private host: UnfinishedHost) {}

  // The change asked about; none when all are answered, or left by **Open in Read-only**.
  get current(): start.UnfinishedChange | null {
    return access.unfinished.length > 0 ? null : (this.list[0] ?? null);
  }

  // Whether the card shows: not while a resume runs or its findings wait over the date's screen. A
  // migration has no screen but the start's.
  get asking(): boolean {
    const away = this.resuming || this.findings !== null;
    return this.current !== null && !(away && this.current.operation !== "migrate");
  }

  // *Save anyway* is a save's or an amend's.
  get mayKeep(): boolean {
    return ["save", "amend"].includes(this.current?.operation ?? "");
  }

  set = (list: start.UnfinishedChange[] | undefined) => {
    this.list = list ?? [];
    this.findings = null;
    access.unfinished = [];
  };

  // **Open in Read-only**: every change is left, its date named on every screen until **Resolve Error**.
  leaveAll = () => {
    this.findings = null;
    access.unfinished = [...new Set(this.list.map((change) => change.date))];
  };

  // After an error: an operation it left unfinished is asked about at once.
  look = async () => {
    if (access.readOnly || this.busy || this.list.length > 0) return;
    try {
      const found = await start.unfinishedChanges();
      if (!this.busy && found.length > 0) this.list = found;
    } catch {
      // The error looked after is shown already; the next start asks.
    }
  };

  // **Resume Operation**, or *Save anyway* on its findings.
  resume = (saveAnyway = false) =>
    this.run(async (change) => {
      this.findings = null;
      this.progress = null;
      if (change.operation !== "migrate") this.host.showDate(change.date);
      this.resuming = true;
      try {
        await this.carryOn(change, saveAnyway);
      } finally {
        this.resuming = false;
      }
    });

  private carryOn = async (change: start.UnfinishedChange, saveAnyway: boolean) => {
    const result = await start.resumeUnfinished(change.name, saveAnyway, (step) => (this.progress = step));
    if (result.errors.length + result.warnings.length > 0) {
      this.findings = { errors: result.errors, warnings: result.warnings };
      return;
    }
    this.list = result.unfinished;
    const notes = [...result.after_save];
    if (result.left_out.length > 0) notes.unshift(startTexts.unfinished.leftOut(result.left_out.length));
    if (notes.length > 0) this.host.error = notes.join(" ");
    this.host.showSaved(startTexts.unfinished.resumed);
    if (change.operation === "fix") this.host.showCheckData(change.date);
  };

  // **Discard**; of a date changed outside Packing, Check data then reads the date.
  discard = () =>
    this.run(async (change) => {
      this.list = await start.discardUnfinished(change.name);
      this.findings = null;
      this.host.showDate(change.date);
      this.host.showSaved(startTexts.unfinished.discarded);
      if (change.cannot_resume === "date_changed") this.host.showCheckData(change.date);
    });

  private run = async (step: (change: start.UnfinishedChange) => Promise<void>) => {
    const change = this.current;
    if (!change || this.busy) return;
    this.busy = true;
    this.host.error = null;
    try {
      if (access.readOnly) this.list = await this.host.leaveReadOnly();
      // Another copy of Packing may have finished it meanwhile.
      if (this.list.some(({ name }) => name === change.name)) await step(change);
      if (this.current === null) await this.host.continueStart();
    } catch (e) {
      this.host.error = String(e);
    }
    this.busy = false;
  };
}
