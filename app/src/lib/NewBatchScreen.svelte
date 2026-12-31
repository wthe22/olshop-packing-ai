<script lang="ts">
  // New batch: choose the label PDFs — the shell keeps the list, so the Sort screen's *Back* shows it again
  // with the files still there — and read them, a progress bar under the list with Cancel; the top *Cancel*
  // discards the draft. A file that cannot be read greys *Read labels* until it is taken off. The read
  // never stops to ask: with nothing found the Sort screen opens; otherwise, or when the check of the 7
  // dates before found orders, the batch stays here: beside each file the marks of its findings, under the
  // list the Problems and Warnings cards (`ReadFindings.svelte`). A problem's **Fix** (`FixDialog.svelte`)
  // puts its answers into the batch at once, but the list keeps showing the read until **Read labels**
  // reads again, the files with problems first: once they are read, their rows and the cards show what they
  // now hold while the rest is read. A file taken off or added keeps every finding and every number. A file
  // of the read taken off is taken out of the batch too, worked out again from the pages already read, each
  // line saying what is left of it. A file added is not in the batch: **Fix** and **Check** work on what
  // was read, and only going on waits for **Read labels**. **Ignore and continue** goes on with the
  // problems left, **Continue** with warnings only. With *Check the 7 dates before* ticked, the read checks
  // them too. The sort rule is chosen on the Sort screen.
  //
  // The same screen is the amend's selection page, reached from the amend's Sort screen's *Back*:
  // titled *Amend batch `<b>`*, with the current selection listed — the batch's own `download/` files
  // in their `state.json` order at first, then what the owner chose — and *Read labels* reading that
  // selection as an amend (`amend`).
  import { onDestroy, onMount, tick } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import * as batch from "../lib/api/batch";
  import { readDraftAgain } from "../lib/api/read";
  import BatchFiles from "./BatchFiles.svelte";
  import { findingsOf, problemInputs, type Finding } from "./findings";
  import { fileFound, fileNumbers, findingStates, numberAdded, type FileFound } from "./findingStates";
  import FixDialog from "./FixDialog.svelte";
  import { stepsOf, type FixScope } from "./fixSteps";
  import { stillListed } from "./readProblems";
  import ReadFindings from "./ReadFindings.svelte";
  import ReadSaved from "./ReadSaved.svelte";
  import type { InputFile } from "./inputView";
  import DayTitle from "./DayTitle.svelte";
  import { texts } from "../texts";

  let {
    day,
    today,
    batchNumber,
    amend,
    files,
    onFiles,
    checkBefore = $bindable(),
    reading = $bindable(false),
    lastRead,
    draftOpen,
    onPlan,
    onResult,
    onContinue,
    onCancel,
    onView,
  }: {
    // The open date, which the batch is saved into, shown over the bar; and today.
    day: string;
    today: string;
    batchNumber: number;
    // The batch being redone on an amend's selection page,
    // or `null` for a new batch's file list. Decides the title, the order the files are listed
    // and read in, and that *Read labels* reads an amend.
    amend: number | null;
    // The chosen files. The shell keeps them, so *Back* on the Sort screen shows this list again
    // with the files still there.
    files: batch.FileCheck[];
    onFiles: (files: batch.FileCheck[]) => void;
    // The tick *Check the 7 dates before*, which the shell keeps with the files.
    checkBefore: boolean;
    // The labels are being read, which the shell greys what waits for it by.
    reading?: boolean;
    // The last read that went through, shown while the list is the one it read. `draftOpen`: the
    // back end holds its draft.
    lastRead: batch.ReadResult | null;
    draftOpen: boolean;
    // A read ended, or the batch goes on as it now is: the read the Sort screen shows.
    onPlan: (result: batch.ReadResult) => void;
    // *Check* pressed: the read shown with what it found.
    onResult: (result: batch.ReadResult) => void;
    onContinue: () => void;
    onCancel: () => void;
    // **Open** on a file's row, or a finding's pages: the file in the app's viewer, at the page.
    onView: (file: InputFile, page: number) => void;
  } = $props();

  const words = texts.findings;
  let busy = $state(false);
  let progress = $state<{ page: number; pages: number } | null>(null);
  let stop = $state<batch.ReadStop | null>(null);
  let error = $state<string | null>(null);
  // The files of the last drop that are no PDF, by name: they are not listed.
  let notAdded = $state<string[]>([]);
  // Set while *Cancel* is pressed: the read then returns to the file list, not to a stop message.
  let cancelling = false;
  // A read again: the files read first, and once they are, the read with them new and the files
  // still being read.
  let first = $state<string[]>([]);
  let early = $state<{ result: batch.ReadResult; pending: string[] } | null>(null);
  // The batch as the fixes and the files taken off since the read shown have made it; `null` while
  // nothing was done since.
  let latest = $state.raw<batch.ReadResult | null>(null);
  // The finding whose Fix is open.
  let fixing = $state<FixScope | null>(null);
  let going = $state(false);
  let goError = $state<string | null>(null);
  let checking = $state(false);
  let checkError = $state<string | null>(null);
  // The numbers of the files added since the read shown, by path; none once a read went through.
  let added = $state(new Map<string, number>());
  // What a hover lights: a file, by its path, or a finding, by its mark; and the finding just gone to.
  let hover = $state<{ path: string } | { mark: string } | null>(null);
  let flash = $state<string | null>(null);
  let flashTimer: ReturnType<typeof setTimeout> | undefined;

  const totalPages = $derived(files.reduce((sum, file) => sum + (file.pages ?? 0), 0));
  // The files in the order they were added (an amend: its own inputs first, in the `state.json`
  // order); the labels are read in this order.
  const listed = $derived(files);
  const paths = $derived(listed.map((file) => file.path));
  // The open draft's read stands under the list, the list changed since or not.
  const opened = $derived(draftOpen && lastRead !== null ? lastRead : null);
  // The read shown: while reading again, the one with the files with problems new once they are read.
  const shown = $derived(early?.result ?? opened);
  const shownPaths = $derived(shown?.inputs.map((input) => input.path) ?? null);
  const current = $derived(latest ?? opened);
  const inBatch = (path: string) => current?.inputs.some((input) => input.path === path) ?? false;
  // The files listed that the batch does not hold, added since the read: going on waits for **Read
  // labels**, as it does with none of the batch's listed.
  const unread = $derived(opened === null || reading ? 0 : paths.filter((path) => !inBatch(path)).length);
  const canGo = $derived(unread === 0 && !busy && paths.some(inBatch));
  const findings = $derived(shown ? findingsOf(shown) : []);
  const states = $derived(shown ? findingStates(findings, shown, paths, reading ? null : latest) : new Map());
  const numbers = $derived(fileNumbers(shownPaths, paths, added));
  // The files being read again, while the files with problems were read first.
  const pending = $derived(!reading ? [] : early ? early.pending : first);
  const problemsLeft = $derived(findings.some((finding) => finding.problem && !states.get(finding.mark)?.solved));
  const note = $derived(notAdded.length === 0 ? null : texts.readProblems.notAdded(notAdded));
  const firstPages = $derived(
    listed.filter((file) => first.includes(file.path)).reduce((sum, file) => sum + (file.pages ?? 0), 0),
  );
  // What a hover lights: a file and the findings that name it, or a finding and the files it names.
  const litMarks = $derived.by(() => {
    if (hover === null) return [];
    if ("mark" in hover) return [hover.mark];
    const input = shownPaths?.indexOf(hover.path) ?? -1;
    return findings.filter((finding) => finding.files.includes(input)).map((finding) => finding.mark);
  });
  const litPaths = $derived.by(() => {
    if (hover === null) return [];
    if ("path" in hover) return [hover.path];
    const mark = hover.mark;
    const finding = findings.find((one) => one.mark === mark);
    return (finding?.files ?? []).map((input) => shownPaths?.[input] ?? "");
  });

  // What the list says beside a file, from the read shown.
  function foundOf(path: string): FileFound {
    if (pending.includes(path)) return { kind: "reading" };
    const input = shownPaths?.indexOf(path) ?? -1;
    return fileFound(input < 0 ? null : input, findings, states);
  }

  // A finding's Fix asks about its files in the batch as it now is, which numbers them afresh once a
  // file was taken off.
  const scopeOf = (finding: Finding): FixScope => ({
    kind: finding.kind as FixScope["kind"],
    files: finding.files
      .map((input) => current?.inputs.findIndex((now) => now.path === shownPaths?.[input]) ?? -1)
      .filter((input) => input >= 0),
    orders: finding.orders,
  });

  // A mark beside a file: its finding's line scrolled into view, lit for a moment.
  async function goTo(mark: string) {
    flash = null;
    clearTimeout(flashTimer);
    await tick();
    flash = mark;
    document.getElementById(`finding-${mark}`)?.scrollIntoView?.({ block: "center", behavior: "smooth" });
    flashTimer = setTimeout(() => (flash = null), 1400);
  }

  onDestroy(() => clearTimeout(flashTimer));

  // The file a page falls into, from the per-file page counts (the read order is the list's).
  // `page` counts from 1.
  const readingFile = $derived.by(() => {
    if (!progress) return { file: 1, files: listed.length };
    let done = 0;
    for (let i = 0; i < listed.length; i += 1) {
      done += listed[i].pages ?? 0;
      if (progress.page <= done) return { file: i + 1, files: listed.length };
    }
    return { file: listed.length, files: listed.length };
  });

  const progressText = $derived.by(() => {
    const page = progress?.page ?? 0;
    const pages = progress?.pages ?? totalPages;
    if (first.length === 0) return texts.newBatch.reading(page, pages, readingFile.file, readingFile.files);
    if (early === null && page <= firstPages) return words.readingFirst(page, firstPages);
    return words.readingRest(page, pages);
  });

  const isPdf = (path: string) => path.toLowerCase().endsWith(".pdf");
  const isListed = (path: string) => files.some((file) => file.path.toLowerCase() === path.toLowerCase());

  // The same PDF by its name and its bytes: an amend lists the data folder's copies of its own files.
  const isSame = (chosen: batch.FileCheck) =>
    files.some((file) => file.sha256 === chosen.sha256 && file.name.toLowerCase() === chosen.name.toLowerCase());

  // A file listed already is listed once, and nothing is said; the same bytes under another name are
  // listed and marked, and grey *Read labels* until one is taken off. A dropped file that
  // is no PDF is not listed: a line names it. The files of one drop or choice go after the list, by
  // name (= download time and part number); after a read, each gets the next number.
  async function addPaths(chosen: string[]) {
    notAdded = chosen.filter((path) => !isPdf(path)).map((path) => path.split(/[\\/]/).pop() ?? path);
    const wanted = chosen.filter(isPdf).filter((path) => !isListed(path));
    if (wanted.length === 0) return;
    busy = true;
    error = null;
    try {
      const checked = (await batch.checkFiles(day, wanted, amend)).sort((a, b) => a.name.localeCompare(b.name));
      // Another drop may have listed one of them meanwhile.
      const fresh = checked.filter((file) => !isListed(file.path) && !isSame(file));
      if (fresh.length > 0 && !gone) {
        const read = shownPaths;
        if (read !== null) {
          const since = fresh.map((file) => file.path).filter((path) => !read.includes(path));
          added = numberAdded(read.length, added, since);
        }
        stop = stillListed(stop, [...files, ...fresh]);
        onFiles([...files, ...fresh]);
      }
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }

  async function pickFiles() {
    const picked = await open({
      multiple: true,
      filters: [{ name: "PDF", extensions: ["pdf"] }],
    });
    if (!picked) return;
    await addPaths(typeof picked === "string" ? [picked] : picked);
  }

  // The file's own problems go with it; every other file's stay (`stillListed`). A file of the batch
  // read is taken out of the batch too, unless it is the last one listed.
  async function remove(path: string) {
    notAdded = [];
    const rest = files.filter((file) => file.path !== path);
    stop = stillListed(stop, rest);
    onFiles(rest);
    if (!inBatch(path) || !rest.some((file) => inBatch(file.path))) return;
    try {
      latest = await batch.takeOffFile(path);
    } catch (e) {
      error = String(e);
    }
  }

  async function check() {
    checking = true;
    checkError = null;
    try {
      const found = await batch.checkEarlier();
      if (latest) latest = found;
      if (opened && !gone) onResult({ ...opened, earlier: found.earlier });
    } catch (e) {
      checkError = String(e);
    }
    checking = false;
  }

  // *Read labels*: every file again, those the read shown found problems in first. A stop keeps the
  // read that stood.
  async function read() {
    if (listed.length === 0) return;
    const stood = draftOpen ? lastRead : null;
    const troubled = stood ? problemInputs(findingsOf(stood)).map((input) => stood.inputs[input].path) : [];
    const paths = listed.map((file) => file.path);
    first = paths.filter((path) => troubled.includes(path));
    reading = true;
    cancelling = false;
    progress = null;
    early = null;
    stop = null;
    error = null;
    goError = null;
    // A draft the screen does not know of (the window was reloaded) is no read that stood.
    if (!stood) await batch.discardDraft();
    const unlisten = await listen<batch.ReadProgress>("read-progress", (event) => {
      progress = event.payload;
    });
    const unlistenEarly = await listen<batch.ReadResult>("read-early", (event) => {
      early = { result: event.payload, pending: paths.filter((path) => !first.includes(path)) };
    });
    let result: batch.ReadResult | null = null;
    try {
      result = await batch.readLabels(day, paths, first, amend);
    } catch (e) {
      // *Cancel* returns to the file list; any other stop stands under its file.
      if (!cancelling) stop = batch.readStopOf(e);
    }
    unlisten();
    unlistenEarly();
    reading = false;
    progress = null;
    early = null;
    first = [];
    if (result && !gone) await done(result);
  }

  // A read ended: the dates before are checked when ticked; with nothing found the Sort screen opens. With a
  // problem or a warning, or when the check failed or found orders saved before, the batch stays here until
  // **Ignore and continue** or **Continue** is pressed.
  async function done(result: batch.ReadResult) {
    latest = null;
    added = new Map();
    let failed = false;
    if (checkBefore) {
      checking = true;
      checkError = null;
      try {
        result = await batch.checkEarlier();
      } catch (e) {
        checkError = String(e);
        failed = true;
      }
      checking = false;
      if (gone) return;
    }
    onPlan(result);
    const savedBefore = (result.earlier?.length ?? 0) > 0;
    // A PDF dropped while the others were read is not in the batch; one still looked at is not listed yet.
    const dropped = busy || files.some((file) => !result.inputs.some((input) => input.path === file.path));
    if (!failed && !savedBefore && !dropped && findingsOf(result).length === 0) onContinue();
  }

  // The screen left, for another date: the shell let the batch go with its read, and an answer that still
  // comes changes nothing.
  let gone = false;
  onDestroy(() => (gone = true));

  // *Ignore and continue*, *Continue*: the batch as it now is, the fixes given in it, to the Sort screen.
  async function go() {
    going = true;
    goError = null;
    try {
      const read = await readDraftAgain();
      if (gone) return;
      onPlan(read);
      onContinue();
    } catch (e) {
      goError = String(e);
    }
    going = false;
  }

  async function cancel() {
    if (reading) {
      cancelling = true;
      await batch.cancelRead();
      return;
    }
    onCancel();
  }

  onMount(() => {
    // Dropping PDFs on the window does the same as *Add files*.
    let unlisten: (() => void) | undefined;
    getCurrentWebview()
      .onDragDropEvent((event) => {
        if (event.payload.type === "drop") {
          addPaths(event.payload.paths);
        }
      })
      .then((fn) => (unlisten = fn));
    return () => unlisten?.();
  });
</script>

<main>
  <div class="day-top">
    <DayTitle {day} {today} inBatch />
    <div class="bar">
      <h2>{amend === null ? texts.newBatch.title(batchNumber) : texts.newBatch.amendTitle(amend)}</h2>
      <span class="grow"></span>
      <button onclick={cancel}>{texts.newBatch.cancel}</button>
    </div>
  </div>

  {#snippet readingProgress()}
    {#if checking && !reading}
      <p class="muted reading">{texts.repeats.checking}</p>
    {:else}
      <div class="reading">
        <p class="muted">{progressText}</p>
        <div class="bar-line">
          <progress max={progress?.pages ?? totalPages} value={progress?.page ?? 0}></progress>
          <button onclick={cancel}>{texts.newBatch.cancel}</button>
        </div>
      </div>
    {/if}
  {/snippet}

  {#snippet readPanel()}
    {#if shown}
      <ReadFindings
        {findings}
        inputs={shown.inputs}
        {states}
        fix={{
          can: (finding) => !reading && current !== null && stepsOf(scopeOf(finding), current).length > 0,
          onFix: (finding) => (fixing = scopeOf(finding)),
        }}
        lit={litMarks}
        {flash}
        onHover={(mark) => (hover = mark === null ? null : { mark })}
        onOpen={onView}
      />
      {#if !reading}
        <ReadSaved
          earlier={current?.earlier ?? null}
          {checking}
          error={checkError}
          {numbers}
          onCheck={check}
          onOpen={onView}
        />
      {/if}
      {#if goError}<p class="error">{goError}</p>{/if}
    {/if}
  {/snippet}

  <BatchFiles
    {listed}
    {totalPages}
    {busy}
    {error}
    {note}
    {stop}
    {numbers}
    found={shown ? foundOf : null}
    {unread}
    lit={{
      paths: litPaths,
      onHover: (path) => (hover = path === null ? null : { path }),
      onGo: goTo,
    }}
    reading={reading || (checking && !opened) ? readingProgress : null}
    bind:checkBefore
    after={shown ? readPanel : null}
    go={opened && !reading
      ? {
          label: problemsLeft ? words.ignore : words.continue,
          title: unread > 0 ? words.unreadTitle : undefined,
          primary: !problemsLeft && canGo,
          busy: going,
          disabled: !canGo,
          onGo: go,
        }
      : null}
    onAdd={pickFiles}
    onOpen={(file) => onView(file, 1)}
    onRemove={remove}
    onRead={read}
  />

  {#if fixing && current}
    <FixDialog
      scope={fixing}
      result={current}
      fileNumber={(file) => numbers.get(current.inputs[file - 1]?.path ?? "") ?? file}
      onResult={(next) => (latest = next)}
      onClose={() => (fixing = null)}
    />
  {/if}
</main>

<style>
  main {
    padding: 1rem 1.5rem;
  }

  .bar {
    display: flex;
    align-items: center;
  }

  h2 {
    margin: 0;
    font-size: 1.1rem;
  }

  .grow {
    flex: 1;
  }

  /* The progress under the file list, in its foot's place. */
  .reading {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding-top: 0.5rem;
  }

  .bar-line {
    display: flex;
    align-items: center;
    gap: 1rem;
  }

  .bar-line progress {
    flex: 1;
    height: 1.1rem;
  }

  .muted {
    margin: 0;
    color: var(--text-muted);
  }
</style>
