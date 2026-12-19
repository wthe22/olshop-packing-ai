<script lang="ts">
  // A batch's file list: the drop hint with *Add files*, the chosen label PDFs and the foot with
  // the selection summary, the tick, *Ignore and continue* or *Continue* while a read stands, and *Read
  // labels*, which reads again. Every row keeps its name, pages, download time and *Remove* in the same
  // columns; what the read found of a file (*OK*, *3 problems*) and a file that cannot be read stand
  // after the name in the room it leaves, and a mark opens what to do under it. The file's warnings
  // stand under its row (`under`), so a file with warnings only says nothing beside its name. A file
  // that cannot be read greys *Read labels*, and a line under the list says so. After a read, the
  // files it found nothing in are listed first, those with problems last. While the labels are read
  // the screen's progress stands in the foot's place. The screen keeps the list and runs the
  // commands; nothing is read or written here.
  import type { Snippet } from "svelte";
  import type { FileCheck, ReadStop } from "../lib/api/batch";
  import type { ReportView } from "../lib/api/read";
  import { showInFolder } from "../lib/api/start";
  import { blockedFiles, marker, marksByFile, shownOrder, unfiledLines, type FileStatus } from "./readProblems";
  import Icon from "./Icon.svelte";
  import { texts } from "../texts";

  let {
    listed,
    totalPages,
    busy,
    error,
    note,
    stop,
    report,
    statuses,
    reading,
    after,
    under,
    go,
    checkBefore = $bindable(),
    onAdd,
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
    // The read shown, for the order of the list; `null` before a read.
    report: ReportView | null;
    // What the read found in each file, by its path.
    statuses: Map<string, FileStatus>;
    // The progress while the labels are read, in the foot's place; `null` when not reading.
    reading: Snippet | null;
    // What stands between the list and the foot: the read's problems.
    after: Snippet | null;
    // What stands under a file's row, by its path: its warnings.
    under: Snippet<[string]> | null;
    // *Ignore and continue* or *Continue* before *Read labels*, while a read stands.
    go: { label: string; title?: string; primary: boolean; busy: boolean; onGo: () => void } | null;
    // The tick beside *Read labels*: the read checks the 7 dates before too.
    checkBefore: boolean;
    onAdd: () => void;
    onRemove: (path: string) => void;
    onRead: () => void;
  } = $props();

  const words = texts.readProblems;
  const found = texts.findings;
  const marks = $derived(marksByFile(listed, stop));
  const blocked = $derived(blockedFiles(marks));
  const unfiled = $derived(unfiledLines(stop, listed));
  const shown = $derived(shownOrder(listed, statuses, report));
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
    {#each shown as { file, number } (file.path)}
      {@const status = statuses.get(file.path)}
      {@const lines = marks.get(file.path) ?? []}
      {@const blocks = lines.some((mark) => mark.blocks)}
      {@const helps = lines.filter((mark) => mark.help !== "")}
      {@const open = opened.includes(file.path)}
      <li class:stopped={blocks}>
        <div class="row">
          <span class="lead">
            <span class="name"><span class="number">{number}</span>{file.name}</span>
            {#if status?.kind === "ok"}
              <span class="status">{found.ok}</span>
            {:else if status?.kind === "reading"}
              <span class="status">{found.reading}</span>
            {:else if status?.kind === "problems"}
              <span class="status bad">{found.problems(status.n)}</span>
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
          <button
            class="remove"
            title={texts.newBatch.removeTitle}
            disabled={reading !== null}
            onclick={() => onRemove(file.path)}>{texts.newBatch.remove}</button
          >
        </div>
        {#if helps.length > 0 && open}
          <dl class="problems">
            {#each lines as mark}
              <dt>{mark.name}</dt>
              <dd>{mark.help}</dd>
            {/each}
          </dl>
        {/if}
        {#if under}{@render under(file.path)}{/if}
      </li>
    {/each}
  </ul>
{/if}

{#if blocked > 0 && !reading}
  <p class="stopped-line">{words.blocked(blocked)}</p>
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
    <p class="muted">{words.rules.help}</p>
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
      <button class:primary={go.primary} disabled={go.busy} title={go.title} onclick={go.onGo}>{go.label}</button>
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

  .files {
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
    border-bottom: 1px solid var(--border-soft);
  }

  .files li:last-child {
    border-bottom: none;
  }

  /* The same columns on every row, marks or not. */
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 6rem 10rem auto;
    align-items: center;
    gap: 0.75rem;
    padding: 0.45rem 0.75rem;
  }

  /* The number hangs in the lead's left room, so a wrapped name and the lines after it stand under the
     name, not under the number. */
  .lead {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    column-gap: 0.75rem;
    row-gap: 0.15rem;
    min-width: 0;
    padding-left: 1.5rem;
  }

  .name {
    overflow-wrap: anywhere;
  }

  /* The file's number, which the lines about repeats and problems name. */
  .number {
    display: inline-block;
    width: 1.5rem;
    margin-left: -1.5rem;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  /* What the read found in the file: muted when nothing, the number of problems red. */
  .status {
    color: var(--text-muted);
    font-size: 0.9rem;
    white-space: nowrap;
  }

  .status.bad {
    color: var(--danger);
    font-weight: 600;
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
