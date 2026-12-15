<script lang="ts">
  // New batch: choose the label PDFs — the shell
  // keeps the list, so the Plan screen's *Back* shows it again with the files still there — read
  // them with a progress bar under the list and Cancel, and open the Plan screen; the top *Cancel*
  // discards the draft. A stop stands under the file it is about, and the files stay listed. A read
  // that went through stays here with what it found under the list: the repeated orders, where a
  // changed order's copy is picked, the orders saved earlier today, and *Check* of the dates before;
  // *Continue to the plan* goes on once each changed order has a pick. The sort rule is chosen on
  // the Plan screen.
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
  import { type Asked, LogoPrompt, needsLogoPrompt } from "../lib/logoPrompt";
  import LogoPromptDialog from "./LogoPrompt.svelte";
  import { addCourier, type CourierEdit } from "./api/couriers";
  import ShopPrompt from "./ShopPrompt.svelte";
  import { needsShopPrompt } from "./shopPrompt";
  import BatchFiles from "./BatchFiles.svelte";
  import { stillListed } from "./readProblems";
  import { fileLines, settled } from "./repeats";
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
  // The files of the last *Add files* or drop already listed by their bytes, each with the listed
  // file; its line goes when that file is taken off.
  let same = $state<{ name: string; listed: batch.FileCheck }[]>([]);
  // Set while *Cancel* is pressed: the read then returns to the file list, not to a stop message.
  let cancelling = false;

  // The logo prompt: after a read, before the Plan screen, each unseen
  // logo, then each unknown instant tag, is asked about once. `asking` is the one shown now; the
  // flow itself is in logoPrompt.ts.
  let prompt = $state<LogoPrompt | null>(null);
  let asking = $state<Asked | null>(null);
  let couriers = $state<string[]>([]);
  let answering = $state(false);

  // The shop prompt: the read with orders that have no account yet, until the owner answers or
  // goes back to the file list.
  let shopCheck = $state<batch.ReadResult | null>(null);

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
  const sameLines = $derived(
    same
      .filter((item) => files.some((file) => file.path === item.listed.path))
      .map((item) => texts.newBatch.sameFile(item.name, item.listed.name)),
  );
  const note = $derived(sameLines.length === 0 ? null : sameLines.join(" "));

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

  async function addPaths(paths: string[]) {
    const fresh = paths.filter(isPdf).filter(
      (path) => !files.some((file) => file.path.toLowerCase() === path.toLowerCase()),
    );
    if (fresh.length === 0) return;
    busy = true;
    error = null;
    same = [];
    try {
      const checks = await batch.checkFiles(fresh, amend);
      // One file by its bytes: the same download chosen again from another folder — on an amend,
      // a file the batch already reads from `input\` — is listed once, and a line names both.
      const bySha = new Map(files.map((file) => [file.sha256, file]));
      const added: batch.FileCheck[] = [];
      const found: { name: string; listed: batch.FileCheck }[] = [];
      for (const check of checks) {
        const listed = bySha.get(check.sha256);
        if (listed === undefined) {
          bySha.set(check.sha256, check);
          added.push(check);
        } else {
          found.push({ name: check.name, listed });
        }
      }
      same = found;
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

  // A read ended: ask about the unseen logos first, then about the shops no account lists, then open the
  // Plan screen.
  function begin(result: batch.ReadResult) {
    if (!needsLogoPrompt(result)) {
      toPlan(result);
      return;
    }
    prompt = new LogoPrompt(result, batch.answerLogo, batch.answerTag);
    couriers = result.couriers;
    asking = prompt.current;
  }

  // One answer (a courier name, *Not a courier*, or *I don't know*/Esc, which both send `skip`).
  async function answer(reply: batch.LogoAnswer) {
    if (!prompt || answering) return;
    answering = true;
    error = null;
    try {
      await prompt.answer(reply);
    } catch (e) {
      error = String(e);
    }
    const next = prompt.current;
    asking = next;
    if (next === null) {
      // The list is done: the Plan screen opens with the latest result.
      const done = prompt.latest;
      prompt = null;
      toPlan(done);
    }
    answering = false;
  }

  // *New courier*: written into `parser.toml`, then named the answer; the error, or null.
  async function newCourier(edit: CourierEdit): Promise<string | null> {
    try {
      couriers = (await addCourier(edit)).map((courier) => courier.name);
    } catch (e) {
      return String(e);
    }
    await answer({ kind: "courier", name: edit.name });
    return null;
  }

  // *Skip all*: stop the prompts for the rest of this batch; nothing is sent, the last result
  // opens the Plan screen.
  function skipAll() {
    if (!prompt) return;
    prompt.skipAll();
    const done = prompt.latest;
    prompt = null;
    asking = null;
    toPlan(done);
  }

  function toPlan(result: batch.ReadResult) {
    if (needsShopPrompt(result.shops)) shopCheck = result;
    else onPlan(result);
  }

  // *Skip* on the shop prompt: nothing is written; the orders go to the plan under No account.
  function skipShops() {
    const result = shopCheck;
    shopCheck = null;
    if (result) onPlan(result);
  }

  // *Continue* on the shop prompt: the answers are written and the read goes on to the plan.
  async function answerShops(answer: batch.ShopAnswer): Promise<string | null> {
    try {
      const result = await batch.answerShop(answer);
      shopCheck = null;
      onPlan(result);
      return null;
    } catch (e) {
      return String(e);
    }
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
    // Esc skips only the logo shown: the next unseen logo still asks. On the shop prompt it is
    // Back.
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      if (shopCheck) {
        event.preventDefault();
        shopCheck = null;
      } else if (asking) {
        event.preventDefault();
        answer({ kind: "skip" });
      }
    };
    window.addEventListener("keydown", onKey);
    return () => {
      unlisten?.();
      window.removeEventListener("keydown", onKey);
    };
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
  {/snippet}

  {#snippet readPanel()}
    {#if opened}
      <ReadRepeats repeats={opened.repeats} busy={picking} error={pickError} onPick={pick} />
      <ReadSaved read={opened} {checking} error={checkError} onCheck={check} />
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
    reading={reading ? readingProgress : null}
    after={opened ? readPanel : null}
    next={opened ? { ready: settled(opened.repeats), onContinue } : null}
    onAdd={pickFiles}
    onRemove={remove}
    onRead={read}
  />

  {#if asking}
    <LogoPromptDialog
      logo={asking}
      {couriers}
      busy={answering}
      onAnswer={answer}
      onNewCourier={newCourier}
      onSkipAll={skipAll}
    />
  {/if}

  {#if shopCheck}
    <ShopPrompt
      prompt={shopCheck.shops}
      onBack={() => (shopCheck = null)}
      onSkip={skipShops}
      onContinue={answerShops}
    />
  {/if}

  {#if error && asking}
    <p class="answer-error">{error}</p>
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

  /* An answer to the logo prompt that failed: shown over the prompt's backdrop. */
  .answer-error {
    position: fixed;
    left: 50%;
    bottom: 2rem;
    transform: translateX(-50%);
    margin: 0;
    padding: 0.5rem 1rem;
    background: var(--danger-bg);
    border: 1px solid var(--danger-border);
    border-radius: 6px;
    color: var(--danger);
    z-index: 12;
  }
</style>
