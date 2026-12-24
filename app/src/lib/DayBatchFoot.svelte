<script lang="ts">
  // A batch card's foot on the Day screen: **Summary**, then its folds, each its count and what it
  // counts (the copies and pages left out, the check's errors of a batch saved anyway, the warnings,
  // the input PDFs missing or changed), then **Open folder**. An open fold's list stands under the
  // foot under a small head, in the order of the folds, a group's gap between them: the copies left out
  // as their table, the inputs under what each kind means.
  import type { BatchView } from "./api/day";
  import type { LeftOutRow, PagesRow } from "./repeats";
  import FoldButton from "./FoldButton.svelte";
  import LeftOutTable from "./LeftOutTable.svelte";
  import { texts } from "../texts";

  let {
    batch,
    onSummary,
    onOpenFolder,
  }: {
    batch: BatchView;
    onSummary: () => void;
    onOpenFolder: () => void;
  } = $props();

  type Fold = "leftOut" | "errors" | "warnings" | "inputs";
  let open = $state<Fold[]>([]);
  const toggle = (fold: Fold) => (open = open.includes(fold) ? open.filter((one) => one !== fold) : [...open, fold]);

  const words = texts.day;
  const repeats = texts.repeats;
  const leftOutPages = $derived(
    batch.left_out_pages.reduce((pages, range) => pages + range.page_end - range.page_start + 1, 0),
  );
  const leftOut = $derived(batch.left_out.length + leftOutPages);
  const missing = $derived(batch.inputs_missing.length);
  const changed = $derived(batch.inputs_changed.length);

  const leftOutCopies = $derived(
    batch.left_out.map(
      (copy): LeftOutRow => ({
        order_id: copy.order_id,
        file: copy.input,
        start: copy.page_start,
        end: copy.page_end,
        kept:
          copy.reason === "repeat"
            ? { file: copy.kept_input, page: copy.kept_page }
            : copy.reason === "saved_earlier"
              ? { batch: copy.batch }
              : null,
      }),
    ),
  );
  const pagesInNoCopy = $derived(
    batch.left_out_pages.map(
      (run): PagesRow => ({
        file: run.input,
        start: run.page_start,
        end: run.page_end,
        why: words.pageReason(run.reason),
      }),
    ),
  );
</script>

<div class="foot">
  <button onclick={onSummary}>{words.summary}</button>
  {#if leftOut > 0}
    <FoldButton
      label={repeats.leftOut(batch.left_out.length, leftOutPages)}
      open={open.includes("leftOut")}
      onToggle={() => toggle("leftOut")}
    />
  {/if}
  {#if batch.errors.length > 0}
    <FoldButton
      label={words.savedWithErrors(batch.errors.length)}
      open={open.includes("errors")}
      danger
      warning
      onToggle={() => toggle("errors")}
    />
  {/if}
  {#if batch.warnings.length === 0}
    <span class="muted">{words.warningsNone}</span>
  {:else}
    <FoldButton
      label={words.warnings(batch.warnings.length)}
      open={open.includes("warnings")}
      warning
      onToggle={() => toggle("warnings")}
    />
  {/if}
  {#if missing + changed > 0}
    <FoldButton
      label={words.inputProblems(missing, changed)}
      open={open.includes("inputs")}
      warning
      onToggle={() => toggle("inputs")}
    />
  {/if}
  <span class="grow"></span>
  <button onclick={onOpenFolder}>{words.openFolder}</button>
</div>
{#if open.length > 0}
  <div class="lists">
    {#if open.includes("leftOut")}
      <div class="group">
        <p>{words.leftOutHead}</p>
        <LeftOutTable copies={leftOutCopies} pages={pagesInNoCopy} />
      </div>
    {/if}
    {#if open.includes("errors")}
      <div class="group">
        <p>{words.errorsHead}</p>
        <ul class="errors">
          {#each batch.errors as error}
            <li>{error}</li>
          {/each}
        </ul>
      </div>
    {/if}
    {#if open.includes("warnings")}
      <div class="group">
        <p>{words.warningsHead}</p>
        <ul>
          {#each batch.warnings as warning}
            <li>{warning}</li>
          {/each}
        </ul>
      </div>
    {/if}
    {#if open.includes("inputs") && missing > 0}
      <div class="group">
        <p>{words.inputsMissing(missing)}</p>
        <ul>
          {#each batch.inputs_missing as file}<li>{file}</li>{/each}
        </ul>
      </div>
    {/if}
    {#if open.includes("inputs") && changed > 0}
      <div class="group">
        <p>{words.inputsChanged(changed)}</p>
        <ul>
          {#each batch.inputs_changed as file}<li>{file}</li>{/each}
        </ul>
      </div>
    {/if}
  </div>
{/if}

<style>
  .foot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem 1rem;
    padding: 0.5rem 0.75rem;
  }

  /* On a second line **Open folder** still stands at the right. */
  .grow {
    flex: 1;
  }

  .grow + button {
    margin-left: auto;
  }

  .muted {
    color: var(--text-muted);
  }

  /* The open folds' lists under the foot, each under a small head, one group's gap between them:
     smaller and faint, so the card's rows stay first. */
  .lists {
    display: flex;
    flex-direction: column;
    gap: var(--gap);
    padding: 0 0.75rem var(--gap);
    color: var(--text-muted);
    font-size: 0.9rem;
    overflow-wrap: anywhere;
  }

  .group p {
    margin: 0 0 0.15rem;
    color: var(--text);
    font-weight: 600;
  }

  .group ul {
    margin: 0;
    padding-left: 1.25rem;
  }

  /* The copies left out's table, as on New batch and the Sort screen, inside the card. */
  .group :global(.part) {
    margin: 0;
    box-shadow: none;
  }

  /* The check before saving's errors, kept apart from the warnings. */
  ul.errors {
    color: var(--danger);
  }
</style>
