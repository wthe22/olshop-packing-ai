<script lang="ts">
  // New batch: choose the label PDFs — the shell keeps the list, so the Sort screen's *Back* shows it
  // again with the files still there — and read them, a progress bar under the list with Cancel; the
  // top *Cancel* discards the draft. A file that cannot be read greys *Read labels* until it is taken
  // off. The read never stops to ask: with no problem left the Sort screen opens; otherwise the batch
  // stays here, each file saying what the read found in it, its warnings under it, the Problems card
  // under the list. A problem's **Fix** (`FixDialog.svelte`) puts its answers into the batch at once, but the
  // list keeps showing the read until **Read labels** reads again, the files with problems first:
  // once they are read, their rows and the cards show what they now hold while the rest is read.
  // **Ignore and continue** goes on with the problems left. With *Check the 7 dates before* ticked,
  // the read checks them too. The sort rule is chosen on the Sort screen.
  //
  // The same screen is the amend's selection page, reached from the amend's Sort screen's *Back*:
  // titled *Redo batch `<b>`*, with the current selection listed — the batch's own `download/` files
  // in their `state.json` order at first, then what the owner chose — and *Read labels* reading that
  // selection as an amend (`amend`).
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import * as batch from "../lib/api/batch";
  import { readDraftAgain } from "../lib/api/read";
  import BatchFiles from "./BatchFiles.svelte";
  import { fileWarnings, hasProblems, problemFiles, type ProblemKind } from "./findings";
  import FileWarnings from "./FileWarnings.svelte";
  import { leftAsRepeats, leftOutRows } from "./repeats";
  import FixDialog from "./FixDialog.svelte";
  import { stepsOf } from "./fixSteps";
  import { fileStatuses, stillListed } from "./readProblems";
  import ReadFindings from "./ReadFindings.svelte";
  import ReadSaved from "./ReadSaved.svelte";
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
    lastRead,
    draftOpen,
    onPlan,
    onResult,
    onContinue,
    onCancel,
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
  } = $props();

  const words = texts.findings;
  let busy = $state(false);
  let reading = $state(false);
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
  // The batch as the fixes since the read shown have made it; `null` while none was given.
  let latest = $state<batch.ReadResult | null>(null);
  // The problem whose Fix is open.
  let fixing = $state<ProblemKind | null>(null);
  let going = $state(false);
  let goError = $state<string | null>(null);
  let checking = $state(false);
  let checkError = $state<string | null>(null);

  const totalPages = $derived(files.reduce((sum, file) => sum + (file.pages ?? 0), 0));
  // A new batch lists (and reads) its files by name = download time and part number; an amend
  // keeps the list's order, which is the batch's `download/` copy in the `state.json` order.
  const listed = $derived(
    amend === null ? [...files].sort((a, b) => a.name.localeCompare(b.name)) : [...files],
  );
  const readPaths = $derived(lastRead?.inputs.map((input) => input.path) ?? []);
  // The open draft's read stands under the list only while the list is the one it read.
  const opened = $derived(
    draftOpen &&
      lastRead !== null &&
      readPaths.length === listed.length &&
      readPaths.every((path, index) => path === listed[index].path)
      ? lastRead
      : null,
  );
  // The read shown: while reading again, the one with the files with problems new once they are read.
  const shown = $derived(early?.result ?? opened);
  const statuses = $derived(
    fileStatuses(shown?.report ?? null, !reading ? [] : early ? early.pending : first),
  );
  const current = $derived(latest ?? opened);
  // Each file's warnings and its copies left out as repeats, from the read shown.
  const warnings = $derived(shown ? fileWarnings(shown.report) : new Map());
  const leftOut = $derived(
    shown ? leftOutRows(leftAsRepeats(shown.repeats), shown.inputs.map((input) => input.name)) : [],
  );
  const problemsLeft = $derived(opened !== null && hasProblems(opened.report));
  const note = $derived(notAdded.length === 0 ? null : texts.readProblems.notAdded(notAdded));
  const firstPages = $derived(
    listed.filter((file) => first.includes(file.path)).reduce((sum, file) => sum + (file.pages ?? 0), 0),
  );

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

  // A path listed already is listed once, and nothing is said; a file of the same bytes from another
  // path is listed and marked, and greys *Read labels* until one is taken off. A dropped file that
  // is no PDF is not listed: a line names it.
  async function addPaths(paths: string[]) {
    notAdded = paths.filter((path) => !isPdf(path)).map((path) => path.split(/[\\/]/).pop() ?? path);
    const fresh = paths.filter(isPdf).filter(
      (path) => !files.some((file) => file.path.toLowerCase() === path.toLowerCase()),
    );
    if (fresh.length === 0) return;
    busy = true;
    error = null;
    try {
      const added = await batch.checkFiles(fresh, amend);
      if (added.length > 0) {
        stop = stillListed(stop, [...files, ...added]);
        onFiles([...files, ...added]);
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

  // The file's own problems go with it; every other file's stay (`stillListed`).
  function remove(path: string) {
    notAdded = [];
    const rest = files.filter((file) => file.path !== path);
    stop = stillListed(stop, rest);
    onFiles(rest);
  }

  async function check() {
    checking = true;
    checkError = null;
    try {
      const found = await batch.checkEarlier();
      if (latest) latest = found;
      if (opened) onResult({ ...opened, earlier: found.earlier });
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
    const troubled = stood ? problemFiles(stood.report) : [];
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
      result = await batch.readLabels(paths, first, amend);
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
    if (result) await done(result);
  }

  // A read ended: the dates before are checked when ticked; with no problem left the Sort screen
  // opens, warnings or not; otherwise, or when the check failed, the batch stays here.
  async function done(result: batch.ReadResult) {
    latest = null;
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
    }
    onPlan(result);
    if (!failed && !hasProblems(result.report)) onContinue();
  }

  // *Ignore and continue*, *Continue*: the batch as it now is, the fixes given in it, to the Sort screen.
  async function go() {
    going = true;
    goError = null;
    try {
      onPlan(await readDraftAgain());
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
  <DayTitle {day} {today} inBatch />
  <div class="bar">
    <h2>{amend === null ? texts.newBatch.title(batchNumber) : texts.newBatch.amendTitle(amend)}</h2>
    <span class="grow"></span>
    <button onclick={cancel}>{texts.newBatch.cancel}</button>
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
        report={shown.report}
        repeats={shown.repeats}
        names={shown.inputs.map((input) => input.name)}
        latest={reading ? null : (latest?.report ?? null)}
        canFix={(kind) => !reading && current !== null && stepsOf(kind, current).length > 0}
        onFix={(kind) => (fixing = kind)}
        withWarnings={false}
      />
      {#if !reading}
        <ReadSaved earlier={shown.earlier} {checking} error={checkError} onCheck={check} />
      {/if}
      {#if goError}<p class="error">{goError}</p>{/if}
    {/if}
  {/snippet}

  {#snippet fileWarningsOf(path: string)}
    {@const rows = statuses.get(path)?.kind === "reading" ? [] : (warnings.get(path) ?? [])}
    {#if rows.length > 0}
      {@const name = shown?.report.files.find((file) => file.path === path)?.name}
      <FileWarnings {rows} copies={leftOut.filter((copy) => copy.file === name)} />
    {/if}
  {/snippet}

  <BatchFiles
    {listed}
    {totalPages}
    {busy}
    {error}
    {note}
    {stop}
    report={shown?.report ?? null}
    {statuses}
    reading={reading || (checking && !opened) ? readingProgress : null}
    bind:checkBefore
    after={shown ? readPanel : null}
    under={shown ? fileWarningsOf : null}
    go={opened && !reading
      ? {
          label: problemsLeft ? words.ignore : words.continue,
          title: problemsLeft ? words.ignoreTitle : undefined,
          primary: !problemsLeft,
          busy: going,
          onGo: go,
        }
      : null}
    onAdd={pickFiles}
    onRemove={remove}
    onRead={read}
  />

  {#if fixing && current}
    <FixDialog kind={fixing} result={current} onResult={(next) => (latest = next)} onClose={() => (fixing = null)} />
  {/if}
</main>

<style>
  main {
    padding: 1rem 1.5rem;
  }

  .bar {
    display: flex;
    align-items: center;
    margin-bottom: 0.75rem;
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
