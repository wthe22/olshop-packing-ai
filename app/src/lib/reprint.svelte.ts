// The Reprint screen's state (ui/reprint.md): the group PDF picked, the page of it shown, the pages to
// reprint, **Print**, and once none is left the Day screen's **Printed** tick. The list lives only while the screen
// is open: nothing of it is kept.

import * as dayData from "./api/day";
import { confirmBox } from "./confirm.svelte";
import { access } from "./readOnly.svelte";
import { PageFinder } from "./pageFinder.svelte";
import { pagesOf, withTyped, withoutPage, type PageRange } from "./pageRanges";
import type { PickGroup, PickItem } from "./PickList.svelte";
import type { Shell } from "./shell.svelte";
import { texts } from "../texts";

type Under = Pick<
  Shell,
  "day" | "today" | "overview" | "outputs" | "writing" | "waitFor" | "showAfterSave" | "refreshOverview" | "closeOverlay"
>;

// The group PDFs of a batch that can be printed: there, or made again first, which a date that is read
// only (`locked`) does not do.
export const printable = (batch: dayData.BatchView, locked: boolean) =>
  batch.pdfs.filter((pdf) => pdf.problem === null || (pdf.problem === "gone" && !locked));

const words = texts.reprint;

// The mark of a group PDF in the list, as the Day screen: ticked **Printed**, only *Sent*, or neither.
const markOf = ({ printed, sent }: dayData.GroupPdfView): PickItem["mark"] => {
  if (printed) return { done: true, title: words.done };
  return sent ? { done: false, word: words.sent, title: words.sentAt(sent) } : { done: false, title: words.notDone };
};

export class ReprintState {
  // The file name of the PDF picked.
  file = $state<string | null>(null);
  typed = $state("");
  ranges = $state.raw<PageRange[]>([]);
  // Why nothing was added or printed.
  why = $state<string | null>(null);
  // The page of the PDF shown beside the list.
  readonly finder = new PageFinder();

  private readonly shell: Under;

  constructor(shell: Under) {
    this.shell = shell;
  }

  private batches = $derived.by(() =>
    (this.shell.overview?.batches ?? []).map((batch) => ({
      batch: batch.batch,
      pdfs: printable(batch, this.isLocked),
    })),
  );

  // The list, a batch over its group PDFs, as on the Day screen.
  groups = $derived.by((): PickGroup[] =>
    this.batches
      .filter(({ pdfs }) => pdfs.length > 0)
      .map(({ batch, pdfs }, at) => ({
        key: `${batch}`,
        head: texts.day.batch(batch),
        items: pdfs.map((pdf) => ({
          key: pdf.file,
          code: `${batch}-${pdf.group}`,
          name: pdf.name,
          off: false,
          count: pdf.pages,
          mark: markOf(pdf),
        })),
        extra: null,
        onAdd: null,
        counted: at === 0 ? words.pagesHead : undefined,
        marked: at === 0 ? words.printedHead : undefined,
      })),
  );

  // The PDF picked, with its code (`2-A`).
  pdf = $derived.by(() => {
    for (const { batch, pdfs } of this.batches) {
      const pdf = pdfs.find(({ file }) => file === this.file);
      if (pdf) return { ...pdf, batch, code: `${batch}-${pdf.group}` };
    }
    return null;
  });

  // The list with what is still in the box, which **Print** adds first; or why that is wrong.
  private all = $derived.by(() => withTyped(this.typed, this.pdf?.pages ?? 0, this.ranges));
  // How many pages **Print** prints.
  left = $derived.by(() => pagesOf(typeof this.all === "function" ? this.ranges : this.all).length);
  // Nothing to print, and nothing typed: the PDF may be marked as printed.
  isEmpty = $derived.by(() => this.left === 0 && this.typed.trim() === "");
  // A past date that is read only: the tick is not changed.
  isLocked = $derived.by(() => access.pastLocked(this.shell.day, this.shell.today));

  // Whether the list may go, with what is still in the box: it is empty, or the owner discards it.
  private leave = async () =>
    this.left === 0 || (await confirmBox.ask(words.askDiscard(this.left, this.pdf?.code ?? "")));

  close = async () => {
    if (await this.leave()) this.shell.closeOverlay();
  };

  // Another PDF of the list, shown at its first page.
  pick = async (file: string) => {
    if (file === this.file || this.shell.writing || !(await this.leave())) return;
    this.file = file;
    this.typed = "";
    this.ranges = [];
    this.why = null;
    this.finder.clear();
    await this.wait(texts.day.writingAgain(file), async () => {
      if (await this.ready(file)) await this.finder.open(this.shell.day, file);
      else this.finder.show(1);
    });
  };

  // **Add**: a chip for each page or range typed, the first of them shown. When one is wrong none is added,
  // and the text stays.
  add = (): boolean => this.take(words.notAdded);

  // What is typed, into the list; or why not, ending in `outcome`, what the press then did not do.
  private take = (outcome: string): boolean => {
    const { all } = this;
    if (typeof all === "function") {
      this.why = all(outcome);
      return false;
    }
    this.why = null;
    const added = all.find((range) => !this.ranges.includes(range));
    this.ranges = all;
    this.typed = "";
    if (added) this.finder.show(added.first);
    return true;
  };

  private pages = $derived.by(() => pagesOf(this.ranges));
  // The page shown is in the list.
  isListed = $derived.by(() => this.pages.includes(this.finder.page));
  // The pages of the list next to the page shown, which itself may not be in it; null when there is none.
  before = $derived.by(() => this.pages.filter((page) => page < this.finder.page).at(-1) ?? null);
  after = $derived.by(() => this.pages.find((page) => page > this.finder.page) ?? null);

  // The preview's **Add**: the page shown.
  addShown = () => {
    const { page } = this.finder;
    if (!this.isListed) this.ranges = [...this.ranges, { first: page, last: page }].sort((a, b) => a.first - b.first);
    this.why = null;
  };

  // The PDF in the app's viewer, at the page shown.
  openShown = () => {
    if (this.file !== null) void this.shell.outputs.view(this.shell.day, this.file, this.finder.page);
  };

  // A chip's ×: it printed properly.
  remove = (range: PageRange) => {
    this.ranges = this.ranges.filter((one) => one !== range);
    this.why = null;
  };

  // The × beside the arrows: the page shown printed properly, and the next one of the list is shown. After the last
  // one the page stays, so a page already looked at is never the next to be deleted.
  removeShown = () => {
    const { after } = this;
    this.ranges = withoutPage(this.ranges, this.finder.page);
    this.why = null;
    if (after !== null) this.finder.show(after);
  };

  // **Print**: what is still in the box is added first, then the print preview shows every page of the
  // list. The chips stay until the owner has looked at the paper.
  print = async () => {
    if (!this.take(words.notPrinted) || this.file === null || this.ranges.length === 0) return;
    const { day, outputs } = this.shell;
    const file = this.file;
    await this.wait(words.preparing, async () => {
      if (await this.ready(file)) await outputs.preview(await dayData.reprintPdf(day, file, pagesOf(this.ranges)));
    });
  };

  // **Mark as done** and **Mark as not done**: the Day screen's **Printed** tick of the PDF picked.
  mark = async () => {
    if (this.pdf === null) return;
    const { batch, group, printed } = this.pdf;
    this.why = null;
    try {
      await this.shell.outputs.markPrinted(batch, group, !printed);
    } catch (e) {
      this.why = String(e);
    }
  };

  // Run `job` under the shell's dialog; why it failed is said on this screen, which covers the shell's.
  private wait = (text: string, job: () => Promise<void>) =>
    this.shell.waitFor(text, () => job().catch((e) => void (this.why = String(e))));

  // Whether the PDF is there; one not in the folder is made again first, as the Day screen's **Open** does.
  private ready = async (file: string): Promise<boolean> => {
    const ready = await dayData.printOutput(this.shell.day, file);
    if (ready.kind === "not_kept") this.why = texts.day.restoreFailed(file, ready.errors);
    if (ready.kind === "written_again") this.shell.showAfterSave(ready.after_save);
    if (ready.kind !== "opened") await this.shell.refreshOverview();
    return ready.kind !== "not_kept";
  };
}
