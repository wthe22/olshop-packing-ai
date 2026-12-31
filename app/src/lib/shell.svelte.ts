// The app shell's state and commands: it finds the data folder, keeps the current
// day and screen, routes the Tauri commands, and decides which overlay opens over the current
// screen (an open draft is kept). The markup is `+page.svelte` and the overlay dialogs are
// `Overlays.svelte`; nothing is decided there.

import { open, save } from "@tauri-apps/plugin-dialog";
import * as start from "./api/start";
import * as dayData from "./api/day";
import { PanelList } from "./panelList.svelte";
import * as summaryData from "./api/summary";
import type { SummaryOrder } from "./api/summary";
import { DayOutputs } from "./dayOutputs.svelte";
import { PdfView } from "./pdfView.svelte";
import { DayFiles } from "./dayFiles.svelte";
import { Archiving } from "./archiving.svelte";
import { UnfinishedChanges, isSave } from "./unfinished.svelte";
import { texts } from "../texts";
import { startTexts } from "../startTexts";
import { PreparedBatch } from "./preparedBatch.svelte";
import { confirmBox } from "./confirm.svelte";
import { access } from "./readOnly.svelte";
import type { Theme } from "./theme";

// The screens the shell routes between; the batch flow's screens are not in the nav.
export type Screen = "day" | "summary" | "new-batch" | "plan";
export type OverlayId =
  | "search"
  | "summary"
  | "reminders"
  | "shops"
  | "sort-rules"
  | "parse-rules"
  | "settings"
  | "archive"
  | "changelog"
  | "check-data"
  | "reprint";

// A write the owner waits for shows its dialog only when it takes longer than this, so an *Open*
// of a file that is there does not flash one.
const WORKING_DELAY_MS = 200;

export class Shell {
  ready = $state(false);
  needsFolder = $state(true);
  busy = $state(false);
  error = $state<string | null>(null);

  today = $state("");
  day = $state("");
  exeDir = $state("");
  dataFolder = $state<string | null>(null);
  // Why the data folder could not be opened as usual: while there is one, **Open in Read-only** is
  // offered, or **Choose another folder** when it is not there, and no date opens.
  openProblem = $state<string | null>(null);
  folderMissing = $state(false);
  // The dates saved by an older version: while there is one, **Migrate** and **Open in Read-only** are
  // offered, nothing is written and no date opens.
  migration = $state<start.Migration | null>(null);
  // A migration ran and left files: the card then names why.
  migrationLeft = $state(false);
  // `Migrating dates: 12 of 300` while the dates are written.
  migrationProgress = $state<string | null>(null);
  // The theme `packing-app.toml` names; `+page.svelte` shows it.
  theme = $state<Theme>("system");
  // The program's shown version, for the title bar's brand text; the OS
  // window title is set from the same one-place text on the Rust side at start.
  version = $state("");
  overview = $state.raw<dayData.DayOverview | null>(null);
  // The date could not be read, so there is nothing to wait for.
  overviewFailed = $state(false);
  about = $state<start.About | null>(null);
  // The side panel: the dates of the data folder, its open months read. It is shown at every start.
  readonly panelList = new PanelList(() => [this.today, this.day], (error) => (this.error = error));
  panelShown = $state(true);
  screen = $state<Screen>("day");
  // The batch the Summary screen shows; `null`: the open date's day summary.
  summaryBatch = $state<number | null>(null);
  // Settings opens over the current screen and closes back to it.
  overlay = $state<OverlayId | null>(null);

  // The date the Check data page checks as it opens; none when the owner opened it.
  toCheck = $state<string | null>(null);

  // The green *Batch n saved* line on the Day screen, shown for a few seconds.
  savedMessage = $state<string | null>(null);
  private savedTimer: ReturnType<typeof setTimeout> | undefined;
  // The dialog line of a file being written that the owner waits for (the day summary, an output
  // written again); `null` while none is shown.
  working = $state<string | null>(null);
  // Such a write is running: a second click starts nothing.
  writing = $state(false);
  // The app's one PDF viewer: an output of the Day and Search screens, an input PDF of New batch.
  readonly viewer = new PdfView();
  // The batch being prepared, from **New batch** or **Amend** until it is saved or let go.
  readonly batch = new PreparedBatch(this);
  // **Print**, *Sent*, the **Printed** tick, *Open* and **Restore** on the Day screen's outputs.
  readonly outputs = new DayOutputs(this);
  // A file of the date changed outside the program or missing, and its **Read only** answer.
  readonly dateFiles = new DayFiles(this);
  // **Archive** of a date or a range, and the archive at start.
  readonly archiving = new Archiving(this);
  // The changes that did not finish, asked about before the older dates and any date.
  readonly unfinished = new UnfinishedChanges(this);

  // The batch number the next save will get (continuing the day).
  nextBatch = $derived((this.overview?.totals.batches ?? 0) + 1);

  // Start the shell: the data folder, today's date and About.
  load = async () => {
    try {
      const info = await start.startInfo();
      this.today = info.today;
      this.day = info.today;
      this.exeDir = info.exe_dir;
      this.dataFolder = info.data_folder;
      this.version = info.version;
      this.theme = info.theme;
      this.needsFolder = info.data_folder === null;
      this.openProblem = info.problem;
      this.folderMissing = info.folder_missing;
      this.migration = info.migration ?? null;
      access.readOnly = info.read_only;
      await this.unfinished.set(info.unfinished);
      if (!this.needsFolder) await this.continueStart();
    } catch (e) {
      this.error = String(e);
    }
    this.ready = true;
  };

  // Settings › Theme: shown at once (the window follows `theme`), then stored.
  chooseTheme = async (theme: Theme) => {
    this.theme = theme;
    try {
      await start.setTheme(theme);
    } catch (e) {
      this.error = String(e);
    }
  };

  // The start goes on once nothing is left to ask: the date and the panel open.
  continueStart = async () => {
    const asking = this.unfinished.current !== null || this.migration !== null;
    if (this.openProblem === null && !asking) await this.afterFolder();
  };

  private afterFolder = async () => {
    await this.refreshPanel();
    await this.refreshOverview();
    try {
      this.about = await start.about();
    } catch (e) {
      this.error = String(e);
    }
    // Not awaited: the window shows first, and the archive's progress over it.
    void this.archiving.atStart();
  };

  // The open date read; an answer that comes after another date was opened is dropped.
  refreshOverview = async () => {
    const day = this.day;
    try {
      const overview = await dayData.dayOverview(day);
      if (day === this.day) this.setOverview(overview);
    } catch (e) {
      if (day !== this.day) return;
      this.error = String(e);
      this.overviewFailed = true;
    }
  };

  // The date on the screen; `null` from the moment another opens until it is read.
  private setOverview(overview: dayData.DayOverview | null) {
    this.overview = overview;
    this.overviewFailed = false;
    access.date = overview?.files.read_only ?? false;
    access.archived = overview?.archived ?? false;
  }

  get panel() {
    return this.panelList.view;
  }

  // The panel's list, read again after each change and when the window regains focus.
  refreshPanel = () => this.panelList.refresh();

  // **Open in Read-only**, for a data folder that cannot be opened as usual, and beside each question of
  // the start: what was asked is asked again at the next one.
  openReadOnly = async () => {
    this.busy = true;
    try {
      await start.openReadOnly();
      access.readOnly = true;
      this.openProblem = null;
      this.unfinished.leaveAll();
      const left = access.unfinished?.date;
      if (left !== undefined) this.showDate(left);
      this.migration = null;
      await this.afterFolder();
    } catch (e) {
      this.error = String(e);
    }
    this.busy = false;
  };

  // Read-only ended, to resume or discard a change: the folder opened again as at start.
  leaveReadOnly = async (): Promise<start.UnfinishedChange[]> => {
    const choice = await start.leaveReadOnly();
    access.readOnly = false;
    this.migration = choice.migration ?? null;
    return choice.unfinished ?? [];
  };

  // **View** on an operation that was interrupted: the screen it was started from.
  openInterrupted = async (change: start.UnfinishedChange): Promise<boolean> => {
    if (change.operation === "migrate") return true;
    this.showDate(change.date);
    await Promise.all([this.refreshPanel(), this.refreshOverview()]);
    if (isSave(change)) return this.batch.reopen(change.name);
    if (change.operation === "fix") this.overlay = "check-data";
    return true;
  };

  saveAgain = () => this.batch.saveAgain();

  // The screen of a date whose change is viewed, finished or taken away.
  showDate = (date: string) => {
    this.viewer.close();
    if (date !== this.day) this.setOverview(null);
    access.edited = null;
    this.savedMessage = null;
    this.day = date;
    this.overlay = null;
    this.screen = "day";
  };

  // The Check data page, which checks `date` as it opens.
  showCheckData = (date: string) => {
    this.toCheck = date;
    this.overlay = "check-data";
  };

  // **Migrate**: the rules files and each date saved by an older version are written again; what
  // could not be stays named with its reason, and the question is asked again.
  migrate = async () => {
    this.busy = true;
    this.error = null;
    this.migrationProgress = null;
    try {
      const left = await start.migrateData((done, all) => {
        this.migrationProgress = startTexts.migration.progress(done, all);
      });
      this.migrationLeft = left.files.length > 0 || (left.parser ?? left.config ?? null) !== null;
      this.migration = this.migrationLeft ? left : null;
      await this.continueStart();
    } catch (e) {
      this.error = String(e);
    }
    this.migrationProgress = null;
    this.busy = false;
  };

  // A folder chosen: it opens, or names why it cannot and offers **Open in Read-only**, or asks about
  // the dates an older version saved.
  private chosen = async (choice: start.FolderChoice) => {
    this.dataFolder = choice.data_folder;
    this.setOverview(null);
    this.needsFolder = false;
    this.openProblem = choice.problem;
    this.folderMissing = choice.folder_missing;
    this.migration = choice.migration ?? null;
    this.migrationLeft = false;
    access.edited = null;
    access.readOnly = choice.read_only;
    await this.unfinished.set(choice.unfinished);
    await this.continueStart();
  };

  useProgramFolder = async () => {
    this.busy = true;
    try {
      await this.chosen(await start.useProgramFolder());
    } catch (e) {
      this.error = String(e);
    }
    this.busy = false;
  };

  chooseFolder = async () => {
    const picked = await this.pickFolder(texts.settings.pickFolder);
    if (!picked) return;
    this.busy = true;
    try {
      await this.chosen(await start.chooseDataFolder(picked));
    } catch (e) {
      this.error = String(e);
    }
    this.busy = false;
  };

  changeFolder = async () => {
    const picked = await this.pickFolder(texts.settings.pickFolder);
    if (!picked) return;
    if (!(await confirmBox.ask(texts.settings.askChange(picked, this.dataFolder ?? "")))) return;
    if (!(await this.batch.leave())) return;
    this.screen = "day";
    try {
      await this.chosen(await start.chooseDataFolder(picked));
    } catch (e) {
      this.error = String(e);
    }
  };

  pickFolder = async (title: string): Promise<string | null> => {
    const picked = await open({ directory: true, multiple: false, title });
    return typeof picked === "string" ? picked : null;
  };

  // What failed after a change was saved: the change stays.
  showAfterSave = (failed: string[]) => {
    if (failed.length === 0) return;
    this.error = failed.join(" ");
    void this.unfinished.look();
  };

  // The green line on the Day screen, shown for a few seconds.
  showSaved(message: string) {
    this.savedMessage = message;
    if (this.savedTimer) clearTimeout(this.savedTimer);
    this.savedTimer = setTimeout(() => (this.savedMessage = null), 6000);
  }

  // A date of the panel opens on the Day screen; a batch being prepared asks first, and an amend of
  // another date still reading its files is let go.
  openDate = async (date: string) => {
    const stays = this.batch.amending && date === this.day;
    if (!stays && !(await this.batch.leave())) return;
    this.error = null;
    this.savedMessage = null;
    access.edited = null;
    if (date !== this.day) this.setOverview(null);
    this.day = date;
    this.overlay = null;
    this.screen = "day";
    await Promise.all([this.refreshOverview(), this.refreshPanel()]);
  };

  togglePanel = () => {
    this.panelShown = !this.panelShown;
  };

  // *Search*, *Summary*, *Reminders*, *Shops*, *Sort rules*, *Settings*, the Archive page and the changelog
  // open over the current screen.
  navigate = (id: OverlayId) => {
    this.overlay = id;
  };

  closeOverlay = () => {
    this.overlay = null;
  };

  // Run a write the owner waits for: its dialog shows after a moment and a second one is not
  // started while it runs. `null` when it did not run or failed (the failure is shown).
  waitFor = async <T>(text: string, job: () => Promise<T>): Promise<T | null> => {
    if (this.writing) return null;
    this.writing = true;
    const shown = setTimeout(() => (this.working = text), WORKING_DELAY_MS);
    try {
      return await job();
    } catch (e) {
      this.error = String(e);
      return null;
    } finally {
      clearTimeout(shown);
      this.working = null;
      this.writing = false;
    }
  };

  openFolder = async (path: string) => {
    try {
      await start.showInFolder(path);
    } catch (e) {
      this.error = String(e);
    }
  };

  // *Day summary* and a batch's *Summary*: the Summary screen of the date (`null`) or of the batch.
  openSummary = (batch: number | null) => {
    this.summaryBatch = batch;
    this.screen = "summary";
  };

  // **Save to PDF** on the Summary screen: the summary in the screen's order, saved where the owner
  // chooses and never into the data folder; the path comes back, or `null` when nothing was saved.
  // The findings of a check that kept nothing are shown.
  saveSummary = async (account: string | null, order: SummaryOrder): Promise<string | null> => {
    const [day, of] = [this.day, this.summaryBatch];
    this.error = null;
    let path: string | null;
    try {
      path = await save({
        defaultPath: texts.summary.fileName(day, of, account),
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
    } catch (e) {
      this.error = String(e);
      return null;
    }
    if (!path) return null;
    const chosen = path;
    const errors = await this.waitFor(texts.summary.saving, () =>
      summaryData.saveSummaryPdf(day, of, account, order, chosen),
    );
    if (errors === null) return null;
    if (errors.length > 0) {
      this.error = errors.join(" ");
      return null;
    }
    return chosen;
  };
}
