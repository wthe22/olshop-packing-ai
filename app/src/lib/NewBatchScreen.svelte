<script lang="ts">
  // New batch: choose the label PDFs — the shell
  // keeps the list, so the Plan screen's *Back* shows it again with the files still there — read
  // them with a progress bar under the list and Cancel; the top *Cancel* discards the draft. A file
  // that cannot be read greys *Read labels* until it is taken off. After the read its questions are
  // asked (`AfterRead.svelte`); a read with nothing to warn about then opens the Plan screen. One
  // that found something stays here with it under the list: the Warnings card, the repeated orders,
  // where a changed order's copy is picked, and *Check* of the dates before; *Continue to the plan*
  // goes on once each changed order has a pick. With *Check the 7 dates before* ticked, the read
  // checks them too once its questions are answered. The sort rule is chosen on the Plan screen.
  //
  // The same screen is the amend's selection page, reached
  // from the amend's Plan screen's *Back*: titled *Redo batch `<b>`*, with the current selection
  // listed — the batch's own `download/` files in their `state.json` order at first, then what the
  // owner chose — and *Read labels* reading that selection as an amend (`amend`).
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import * as batch from "../lib/api/batch";
  import AfterRead from "./AfterRead.svelte";
  import BatchFiles from "./BatchFiles.svelte";
  import { stillListed } from "./readProblems";
  import { fileLines, settled } from "./repeats";
  import { nothingToWarn } from "./report";
  import ReadReport from "./ReadReport.svelte";
  import ReadRepeats from "./ReadRepeats.svelte";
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
    onStopped,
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
    // The chosen files. The shell keeps them, so *Back* on the Plan screen shows this list again
    // with the files still there.
    files: batch.FileCheck[];
    onFiles: (files: batch.FileCheck[]) => void;
    // The tick *Check the 7 dates before*, which the shell keeps with the files.
    checkBefore: boolean;
    // The last read that went through: each listed file that still holds one of its repeats gets
    // its line. `draftOpen`: the back end still holds its draft, which a stopped read lets go.
    lastRead: batch.ReadResult | null;
    draftOpen: boolean;
    onPlan: (result: batch.ReadResult) => void;
    // A read stopped or was cancelled: the earlier draft is gone with it.
    onStopped: () => void;
    // A changed order's copy picked, or *Check* pressed: the read as it now is.
    onResult: (result: batch.ReadResult) => void;
    onContinue: () => void;
    onCancel: () => void;
  } = $props();

  let busy = $state(false);
  let reading = $state(false);
  let progress = $state<{ page: number; pages: number } | null>(null);
  let stop = $state<batch.ReadStop | null>(null);
  let error = $state<string | null>(null);
  // The files of the last drop that are no PDF, by name: they are not listed.
  let notAdded = $state<string[]>([]);
  // Set while *Cancel* is pressed: the read then returns to the file list, not to a stop message.
  let cancelling = false;
  // The read whose questions are being asked.
  let asked = $state<batch.ReadResult | null>(null);

  const totalPages = $derived(files.reduce((sum, file) => sum + (file.pages ?? 0), 0));
  // A new batch lists (and reads) its files by name = download time and part number; an amend
  // keeps the list's order, which is the batch's `download/` copy in the `state.json` order.
  //
  const listed = $derived(
    amend === null ? [...files].sort((a, b) => a.name.localeCompare(b.name)) : [...files],
  );

  const readPaths = $derived(lastRead?.inputs.map((input) => input.path) ?? []);
  const lines = $derived(lastRead ? fileLines(lastRead.repeats, readPaths, listed) : new Map<string, string>());
  // The open draft's read stands under the list only while the list is the one it read.
  const opened = $derived(
    draftOpen &&
      lastRead !== null &&
      readPaths.length === listed.length &&
      readPaths.every((path, index) => path === listed[index].path)
      ? lastRead
      : null,
  );
  let picking = $state(false);
  let pickError = $state<string | null>(null);
  let checking = $state(false);
  let checkError = $state<string | null>(null);
  const note = $derived(notAdded.length === 0 ? null : texts.readProblems.notAdded(notAdded));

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

  async function pick(orderId: string, copy: number | null) {
    picking = true;
    pickError = null;
    try {
      onResult(await batch.pickCopy(orderId, copy));
    } catch (e) {
      pickError = String(e);
    }
    picking = false;
  }

  async function check() {
    checking = true;
    checkError = null;
    try {
      onResult(await batch.checkEarlier());
    } catch (e) {
      checkError = String(e);
    }
    checking = false;
  }

  async function read() {
    if (listed.length === 0) return;
    reading = true;
    cancelling = false;
    progress = null;
    stop = null;
    error = null;
    const unlisten = await listen<batch.ReadProgress>("read-progress", (event) => {
      progress = event.payload;
    });
    let result: batch.ReadResult | null = null;
    try {
      result = await batch.readLabels(
        listed.map((file) => file.path),
        amend,
      );
    } catch (e) {
      // *Cancel* returns to the file list; any other stop stands under its file.
      if (!cancelling) stop = batch.readStopOf(e);
      onStopped();
    }
    unlisten();
    reading = false;
    progress = null;
    if (result) begin(result);
  }

  // A read ended: its questions are asked first (`AfterRead.svelte`).
  function begin(result: batch.ReadResult) {
    asked = result;
  }

  // The questions are done: the dates before are checked when ticked, then a read with nothing to
  // warn about opens the Plan screen; one that found something, or whose check failed, stays on the
  // list with it.
  async function done(result: batch.ReadResult) {
    asked = null;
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
    if (!failed && nothingToWarn(result.report, result.repeats)) onContinue();
  }

  // *Abort* on a question: the read is discarded, the files stay listed.
  async function abort() {
    asked = null;
    await batch.discardDraft();
    onStopped();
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
      <p class="muted">
        {texts.newBatch.reading(
          progress?.page ?? 0,
          progress?.pages ?? totalPages,
          readingFile.file,
          readingFile.files,
        )}
      </p>
      <div class="bar-line">
        <progress max={progress?.pages ?? totalPages} value={progress?.page ?? 0}></progress>
        <button onclick={cancel}>{texts.newBatch.cancel}</button>
      </div>
    </div>
    {/if}
  {/snippet}

  {#snippet readPanel()}
    {#if opened}
      <ReadReport report={opened.report} />
      <ReadRepeats
        repeats={opened.repeats}
        names={opened.inputs.map((input) => input.name)}
        busy={picking}
        error={pickError}
        onPick={pick}
      />
      <ReadSaved earlier={opened.earlier} {checking} error={checkError} onCheck={check} />
    {/if}
  {/snippet}

  <BatchFiles
    {listed}
    {totalPages}
    {busy}
    {error}
    {note}
    alsoIn={lines}
    {stop}
    report={opened?.report ?? null}
    reading={reading || (checking && !opened) ? readingProgress : null}
    bind:checkBefore
    after={opened ? readPanel : null}
    next={opened ? { ready: settled(opened.repeats), onContinue } : null}
    onAdd={pickFiles}
    onRemove={remove}
    onRead={read}
  />

  {#if asked}
    <AfterRead result={asked} onDone={done} onAbort={abort} />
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
