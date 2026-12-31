<script lang="ts">
  // A batch's file list: the drop hint with *Add files*, the label PDFs in the order added, and the foot
  // with the selection summary, the tick, *Ignore and continue* or *Continue* and *Read labels*. Each row
  // keeps its number, name, pages, download time and *Remove* in the same columns; after the name, at one
  // x for the list, *OK*, the marks of its findings (going to their line), *Not read* or *Reading*, then
  // the red mark of a file that cannot be read, which opens what to do and greys *Read labels*. Hovering
  // a file lights it and its findings. The screen keeps the list and runs the commands.
  import type { Snippet } from "svelte";
  import type { FileCheck, ReadStop } from "../lib/api/batch";
  import { showInFolder } from "../lib/api/start";
  import type { FileFound } from "./findingStates";
  import { blockedFiles, marker, marksByFile, unfiledLines } from "./readProblems";
  import FindingMark from "./FindingMark.svelte";
  import Icon from "./Icon.svelte";
  import { texts } from "../texts";

  // *Ignore and continue* or *Continue*: grey while a file listed is not read, `title` saying why.
  interface Go {
    label: string;
    title?: string;
    primary: boolean;
    busy: boolean;
    disabled: boolean;
    onGo: () => void;
  }

  // The files lit by a hover, by path; a hover on a file, and a press on a mark beside it.
  interface Lit {
    paths: string[];
    onHover: (path: string | null) => void;
    onGo: (mark: string) => void;
  }

  let {
    listed,
    totalPages,
    busy,
    error,
    note,
    stop,
    numbers,
    found,
    unread,
    lit,
    reading,
    after,
    go,
    checkBefore = $bindable(),
    onAdd,
    onOpen,
    onRemove,
    onRead,
  }: {
    listed: FileCheck[];
    totalPages: number;
    busy: boolean;
    error: string | null;
    // The files just dropped that are no PDF, named: they are not listed.
    note: string | null;
    stop: ReadStop | null;
    // Each file's number by its path: its place in the read shown, kept when others are taken off.
    numbers: Map<string, number>;
    // What the read shown says beside a file, by its path; `null` before a read.
    found: ((path: string) => FileFound) | null;
    // The files listed that the batch does not hold, added since the read: a line under the list says
    // so, and going on waits for **Read labels**.
    unread: number;
    lit: Lit;
    // The progress while the labels are read, in the foot's place; `null` when not reading.
    reading: Snippet | null;
    // What stands between the list and the foot: the read's findings.
    after: Snippet | null;
    // *Ignore and continue* or *Continue* before *Read labels*, while a read stands.
    go: Go | null;
    // The tick beside *Read labels*: the read checks the 7 dates before too.
    checkBefore: boolean;
    onAdd: () => void;
    // The file in the app's viewer, at any time.
    onOpen: (file: FileCheck) => void;
    onRemove: (path: string) => void;
    onRead: () => void;
  } = $props();

  const words = texts.readProblems;
  const findings = texts.findings;
  const marks = $derived(marksByFile(listed, stop, numbers));
  const blocked = $derived(blockedFiles(marks));
  const unfiled = $derived(unfiledLines(stop, listed));
  // The files whose marks are open, by path.
  let opened = $state<string[]>([]);
  let showError = $state<string | null>(null);

  const toggle = (path: string) =>
    (opened = opened.includes(path) ? opened.filter((item) => item !== path) : [...opened, path]);

  async function show(path: string) {
    showError = null;
    try {
      await showInFolder(path);
    } catch (e) {
      showError = String(e);
    }
  }
</script>

<!-- Once files are listed, the drop area is one slim line, so the list and what the read found keep the room. -->
<div class="drop" class:slim={listed.length > 0}>
  <span>{texts.newBatch.dropHint}</span>
  <button disabled={busy || reading !== null} onclick={onAdd}>{texts.newBatch.addFiles}</button>
</div>

{#if error}
  <p class="error">{error}</p>
{/if}
{#if note}
  <p class="note">{note}</p>
{/if}

{#if listed.length > 0}
  <ul class="files">
    {#each listed as file (file.path)}
      {@const status = found?.(file.path) ?? null}
      {@const lines = marks.get(file.path) ?? []}
      {@const blocks = lines.some((mark) => mark.blocks)}
      {@const helps = lines.filter((mark) => mark.help !== "")}
      {@const open = opened.includes(file.path)}
      <li
        class:stopped={blocks}
        class:lit={lit.paths.includes(file.path)}
        onmouseenter={() => lit.onHover(file.path)}
        onmouseleave={() => lit.onHover(null)}
      >
        <div class="row">
          <span class="name"><span class="number">{numbers.get(file.path) ?? ""}</span>{file.name}</span>
          <span class="lead">
            {#if status?.kind === "ok"}
              <span class="status">{findings.ok}</span>
            {:else if status?.kind === "reading"}
              <span class="status">{findings.reading}</span>
            {:else if status?.kind === "not_read"}
              <em class="status">{findings.notRead}</em>
            {:else if status?.kind === "marks"}
              <span class="marks">
                {#each status.marks as one (one.mark)}
                  <FindingMark {...one} onGo={() => lit.onGo(one.mark)} />
                {/each}
              </span>
            {/if}
            {#if lines.length > 0 && helps.length === 0}
              <span class="used">{lines.map((mark) => mark.name).join(" · ")}</span>
            {:else if lines.length > 0}
              <button class="mark" class:open aria-expanded={open} onclick={() => toggle(file.path)}>
                {marker(lines)}<Icon name="chevron" size={14} />
              </button>
            {/if}
          </span>
          <span class="pages">{file.pages === null ? "" : texts.newBatch.pages(file.pages)}</span>
          <span class="time">{texts.newBatch.downloaded(file.time)}</span>
          <span class="tools">
            <button class="open" onclick={() => onOpen(file)}>{texts.newBatch.open}</button>
            <button
              class="remove"
              title={reading !== null ? texts.newBatch.removeWaits : texts.newBatch.removeTitle}
              disabled={reading !== null}
              onclick={() => onRemove(file.path)}>{texts.newBatch.remove}</button
            >
          </span>
        </div>
        {#if helps.length > 0 && open}
          <dl class="problems">
            {#each lines as mark}
              <dt>{mark.name}</dt>
              <dd>{mark.help}</dd>
            {/each}
          </dl>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

{#if blocked > 0 && !reading}
  <p class="stopped-line">{words.blocked(blocked)}</p>
{/if}
{#if unread > 0 && !reading}
  <p class="unread">{findings.unread(unread)}</p>
{/if}

{#if stop?.rules}
  {@const rules = stop.rules}
  <div class="rules">
    <div class="rules-head">
      <span class="rules-title">{words.rules.title(rules.file)}</span>
      <button onclick={() => show(rules.path)}>{words.rules.show}</button>
    </div>
    {#if rules.line > 0}
      <div class="rules-line"><span class="at">{words.rules.line(rules.line)}</span><code>{rules.text}</code></div>
    {/if}
    <p>{rules.reason}</p>
    {#if rules.line > 0}<p class="muted">{words.rules.help}</p>{/if}
    {#if showError}<p class="error">{showError}</p>{/if}
  </div>
{/if}

{#each unfiled as line}
  <p class="unfiled">{line}</p>
{/each}

{#if after}
  {@render after()}
{/if}

{#if reading}
  {@render reading()}
{:else}
  <div class="foot">
    <span class="selected">
      {#if listed.length > 0}
        {texts.newBatch.selected(listed.length, totalPages)}
      {/if}
    </span>
    <label class="tick" title={texts.repeats.checkBeforeTitle}>
      <input type="checkbox" bind:checked={checkBefore} />
      {texts.repeats.checkBefore}
    </label>
    {#if go}
      <button class:primary={go.primary} disabled={go.busy || go.disabled} title={go.title} onclick={go.onGo}
        >{go.label}</button
      >
    {/if}
    <button
      class:primary={!go?.primary}
      disabled={listed.length === 0 || blocked > 0 || go?.busy}
      title={blocked > 0 ? words.readBlocked : undefined}
      onclick={onRead}
    >
      {texts.newBatch.read}
    </button>
  </div>
{/if}

<style>
  .note {
    color: var(--text-muted);
  }

  .drop {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
    padding: 1.5rem;
    margin-bottom: var(--gap-group);
    border: 2px dashed var(--accent-border);
    border-radius: var(--radius-lg);
    background: var(--surface-2);
    color: var(--text-muted);
  }

  .drop.slim {
    padding: 0.4rem;
    margin-bottom: var(--gap);
  }

  /* One grid down the list, so the marks after the names start at one x on every row: the names take
     the widest one's room, up to half the list, and leave the marks room for two. */
  .files {
    display: grid;
    grid-template-columns: fit-content(50%) minmax(7rem, 1fr) max-content max-content auto;
    column-gap: 0.75rem;
    list-style: none;
    margin: 0 0 var(--gap-group);
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
    overflow: hidden;
  }

  .files li {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    border-bottom: 1px solid var(--border-soft);
    transition: background 0.1s;
  }

  /* Lit by a hover on the file or on one of its findings. */
  .files li.lit {
    background: var(--accent-soft);
    box-shadow: inset 3px 0 0 var(--accent-border);
  }

  .files li:last-child {
    border-bottom: none;
  }

  /* The same columns on every row, marks or not. */
  .row {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
    padding: 0.45rem 0.75rem;
  }

  /* What the read found, then a file's own marks, after the name. */
  .lead {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    column-gap: 0.75rem;
    row-gap: 0.15rem;
    min-width: 0;
  }

  /* The number hangs in the name's left room, so a wrapped name stands under the name. */
  .name {
    min-width: 0;
    padding-left: 2.1rem;
    overflow-wrap: anywhere;
  }

  /* The file's number, which the findings' lines name. */
  .number {
    display: inline-block;
    width: 2.1rem;
    margin-left: -2.1rem;
    padding-right: 0.6rem;
    color: var(--text-muted);
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .marks {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.25rem;
  }

  /* What the read found in the file: muted when nothing, the number of problems red. */
  .status {
    color: var(--text-muted);
    font-size: 0.9rem;
    white-space: nowrap;
  }

  .pages {
    text-align: right;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .time {
    text-align: right;
    white-space: nowrap;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  /* **Open**, then ×, one small button each. */
  .tools {
    display: flex;
    gap: 0.35rem;
  }

  .open,
  .remove {
    padding: 0.1rem 0.5rem;
  }

  /* A problem's mark: red words and a chevron that turns when its lines are open. */
  .mark {
    display: inline-flex;
    align-items: center;
    gap: 0.15rem;
    padding: 0;
    border: none;
    background: none;
    color: var(--danger);
    font-size: 0.9rem;
    font-weight: 600;
    cursor: pointer;
  }

  .mark :global(svg) {
    transform: rotate(90deg);
    transition: transform 0.1s;
  }

  .mark.open :global(svg) {
    transform: rotate(-90deg);
  }

  .files li.stopped {
    box-shadow: inset 3px 0 0 var(--danger);
  }

  .problems {
    grid-column: 1 / -1;
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: 0.2rem 1rem;
    margin: 0;
    padding: 0.4rem 0.75rem 0.6rem 1.75rem;
    background: var(--danger-bg);
    font-size: 0.9rem;
  }

  .problems dt {
    color: var(--danger);
    font-weight: 600;
  }

  .problems dd {
    margin: 0;
    color: var(--text-muted);
  }

  .stopped-line {
    margin: -0.25rem 0 0.75rem;
    color: var(--danger);
  }

  .unread {
    margin: calc(-1 * var(--gap)) 0 var(--gap-group);
  }

  /* A rules file that does not load: the file, its line as written, why, and what to do. */
  .rules {
    margin: 0 0 0.75rem;
    padding: 0.6rem 0.75rem;
    border: 1px solid var(--danger-border);
    border-radius: var(--radius-lg);
    background: var(--danger-bg);
  }

  .rules p {
    margin: 0.35rem 0 0;
  }

  .rules-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
  }

  .rules-title {
    color: var(--danger);
    font-weight: 600;
  }

  .rules-line {
    display: flex;
    align-items: baseline;
    gap: 0.75rem;
    margin-top: 0.4rem;
  }

  .rules-line .at {
    color: var(--text-muted);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .rules-line code {
    padding: 0.1rem 0.4rem;
    background: var(--surface);
    border-radius: 4px;
    overflow-wrap: anywhere;
  }

  .unfiled {
    margin: 0 0 0.75rem;
    padding: 0.5rem 0.75rem;
    border: 1px solid var(--danger-border);
    border-radius: var(--radius-lg);
    background: var(--danger-bg);
    color: var(--danger);
    white-space: pre-wrap;
  }

  /* The screen's foot: a group's gap over it, as over a card; it stays in view at the window's
     bottom while a long read's lists scroll. */
  .foot {
    position: sticky;
    bottom: 0;
    display: flex;
    align-items: center;
    gap: 1rem;
    margin-top: var(--gap-group);
    padding: 0.6rem 0;
    border-top: 1px solid var(--border);
    background: var(--bg);
  }

  .selected {
    flex: 1;
    font-weight: 600;
  }

  .tick {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    cursor: pointer;
  }
</style>
