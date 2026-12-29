// The changes that did not finish, asked about at start before anything else (start.md, *A change
// that did not finish*): the first one's card, **Resume Operation** or **Discard**, whatever state it stopped
// in. A resume whose check found something shows it, for *Save anyway* (a save) or **Discard**.
// When none is left, the start goes on.
import * as start from "./api/start";
import { access } from "./readOnly.svelte";
import { saveStageText } from "../texts";
import { startTexts } from "../startTexts";

// What the card needs of the shell: where an error is told, and the start to go on with.
export interface UnfinishedHost {
  error: string | null;
  continueStart: () => Promise<void>;
}

export interface ResumeFindings {
  errors: string[];
  warnings: string[];
}

export class UnfinishedChanges {
  list = $state<start.UnfinishedChange[]>([]);
  busy = $state(false);
  // The step of a running resume, as the save says it.
  progress = $state<string | null>(null);
  // The check's findings of the first change's resume: it waits for the answer.
  findings = $state<ResumeFindings | null>(null);
  // Left for the next start: by **Open in Read-only**, or neither Resume nor Discard is possible.
  private skipped = $state<string[]>([]);

  constructor(private host: UnfinishedHost) {}

  // The change the card asks about; none when all are answered.
  get current(): start.UnfinishedChange | null {
    return this.list.find((change) => !this.skipped.includes(change.name)) ?? null;
  }

  // How many wait after the current one.
  get more(): number {
    return this.list.filter((change) => !this.skipped.includes(change.name)).length - 1;
  }

  set = (list: start.UnfinishedChange[] | undefined) => {
    this.list = list ?? [];
    this.findings = null;
    this.leave([]);
  };

  // The changes left for the next start, their dates warned about on every screen.
  private leave(changes: start.UnfinishedChange[]) {
    this.skipped = changes.map((change) => change.name);
    access.unfinished = [...new Set(changes.map((change) => change.date))];
  }

  // **Open in Read-only**: every change is left.
  leaveAll = () => this.leave(this.list);

  // **Resume Operation**, or *Save anyway* on its findings.
  resume = (saveAnyway = false) =>
    this.run(async (change) => {
      const result = await start.resumeUnfinished(change.name, saveAnyway, (step) => {
        this.progress = saveStageText(step.stage, step.page, step.pages);
      });
      if (result.errors.length + result.warnings.length > 0) {
        this.findings = { errors: result.errors, warnings: result.warnings };
        return;
      }
      this.findings = null;
      this.list = result.unfinished;
      const notes = [...result.after_save];
      if (result.left_out.length > 0) notes.unshift(startTexts.unfinished.leftOut(result.left_out.length));
      if (notes.length > 0) this.host.error = notes.join(" ");
    });

  discard = () =>
    this.run(async (change) => {
      this.list = await start.discardUnfinished(change.name);
      this.findings = null;
    });

  // Neither is possible: the card is passed for this run, and asked again at the next start.
  skip = async () => {
    const change = this.current;
    if (change) this.leave(this.list.filter(({ name }) => name === change.name || this.skipped.includes(name)));
    await this.goOn();
  };

  private run = async (step: (change: start.UnfinishedChange) => Promise<void>) => {
    const change = this.current;
    if (!change) return;
    this.busy = true;
    this.host.error = null;
    this.progress = null;
    try {
      await step(change);
      await this.goOn();
    } catch (e) {
      this.host.error = String(e);
    }
    this.progress = null;
    this.busy = false;
  };

  private goOn = async () => {
    if (this.current === null) await this.host.continueStart();
  };
}
