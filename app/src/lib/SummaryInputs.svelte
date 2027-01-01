<script lang="ts">
  // A summary's inputs: each label PDF with its shops, its orders and how many of them are combined into
  // another's label, its pages, pages left out and its short hash.
  // Under a file that has any, a line of how many errors and warnings name it, rare enough to get no
  // column; it opens them, closed at first. On the day summary each batch's files stand under its line,
  // which carries the batch's totals, and after its name how many errors and warnings its files have;
  // the last row totals them all.
  import { texts } from "../texts";
  import type { BatchInputs, InputFile } from "./api/summary";
  import Icon from "./Icon.svelte";
  import SummaryCard from "./SummaryCard.svelte";

  let { heading, batches }: { heading: string; batches: BatchInputs[] } = $props();

  const words = texts.summary;
  // An opened list longer than this has a *Hide* under its last line too, so it closes where it ends.
  const long = 4;

  interface Totals {
    orders: number;
    labels: number;
    pages: number;
    left_out: number;
  }

  const sum = (files: InputFile[], of: (file: InputFile) => number) => files.reduce((all, file) => all + of(file), 0);
  const of = (files: InputFile[]): Totals => ({
    orders: sum(files, (file) => file.orders),
    labels: sum(files, (file) => file.labels),
    pages: sum(files, (file) => file.pages),
    left_out: sum(files, (file) => file.left_out),
  });
  // A file's errors, then its warnings; the word is on the first of each kind only.
  const findingsOf = (file: InputFile) => [
    ...file.errors.map((text, n) => ({ text, error: true, first: n === 0 })),
    ...file.warnings.map((text, n) => ({ text, error: false, first: n === 0 })),
  ];
  // A file that some error or warning names.
  const named = (file: InputFile) => file.errors.length + file.warnings.length > 0;
  const day = $derived(batches.length > 1 || batches.some((inputs) => inputs.batch !== null));
  const all = $derived(of(batches.flatMap((inputs) => inputs.files)));
  // The files whose errors and warnings are open, by batch and file.
  let opened: Record<string, boolean> = $state({});
  // The column heads' height: a batch's line stays in view just under them.
  let head = $state(0);
</script>

<!-- `faint`: a 0 that is nothing to look at. A file's 0 orders is the gap looked for, so it stays plain. -->
{#snippet num(n: number, faint = false)}
  <td class="num" class:none={faint && n === 0}>{n}</td>
{/snippet}

{#snippet counts(totals: Totals)}
  {@render num(totals.orders)}
  {@render num(totals.orders - totals.labels, true)}
  {@render num(totals.pages)}
  {@render num(totals.left_out, true)}
{/snippet}

<!-- How many errors and how many warnings name these files: the number in its colour; nothing for none. -->
{#snippet found(files: InputFile[])}
  {@const errors = sum(files, (file) => file.errors.length)}
  {@const warnings = sum(files, (file) => file.warnings.length)}
  {#if errors > 0}<span class="whole"><span class="flag-error">{errors}</span>{" "}{words.findingWord(errors, true)}</span
    >{/if}{#if errors > 0 && warnings > 0}{" · "}{/if}{#if warnings > 0}<span class="whole"
      ><span class="flag-warning">{warnings}</span>{" "}{words.findingWord(warnings, false)}</span
    >{/if}
{/snippet}

<!-- Each name whole with its comma, so a line never starts with one. -->
{#snippet shopList(shops: string[])}
  {#each shops as shop, s (s)}{#if s > 0}{" "}{/if}<span class="whole">{shop}{#if s < shops.length - 1},{/if}</span>{/each}
{/snippet}

{#snippet finding(text: string, error: boolean, first: boolean, inset: boolean)}
  <tr class="finding">
    <td colspan="6" class:inset>
      <div class="line">
        <span class={error ? "flag-error" : "flag-warning"}
          >{first ? (error ? words.finding.error : words.finding.warning) : ""}</span
        >{" "}<span>{text}</span>
      </div>
    </td>
    <td></td>
  </tr>
{/snippet}

<SummaryCard {heading}>
  <div class="inputs" style:--head="{head}px">
    <table>
      <colgroup>
        <col />
        <col class="shops" />
        <col class="count" />
        <col class="count" />
        <col class="count" />
        <col class="count" />
        <col class="hash" />
      </colgroup>
      <thead bind:clientHeight={head}>
        <tr>
          <th>{words.columns.file}</th>
          <th class="shops"><span>{words.columns.shops}</span></th>
          <th class="num">{words.columns.orders}</th>
          <th class="num">{words.columns.combined}</th>
          <th class="num">{words.columns.pages}</th>
          <th class="num">{words.columns.leftOut}</th>
          <th>{words.columns.hash}</th>
        </tr>
      </thead>
      {#each batches as inputs, b (b)}
        {#if inputs.batch !== null}
          <tbody>
            <tr class="batch">
              <td
                ><span class="whole">{words.inputsOf(inputs.batch, inputs.files.length)}</span
                >{#if inputs.files.some(named)}{" · "}{@render found(inputs.files)}{/if}</td
              >
              <td class="shops"></td>
              {@render counts(of(inputs.files))}
              <td></td>
            </tr>
          </tbody>
        {/if}
        {#each inputs.files as file, f (f)}
          {@const inset = inputs.batch !== null}
          {@const findings = findingsOf(file)}
          {@const open = opened[`${b}-${f}`] === true}
          <tbody class="file">
            <tr>
              <td class:inset>
                <span class="name">{file.name}</span>
                {#if file.shops.length > 0}<span class="shops under-name">{@render shopList(file.shops)}</span>{/if}
                {#if findings.length > 0}
                  <span class="found"
                    ><button class="fold" class:open aria-expanded={open} onclick={() => (opened[`${b}-${f}`] = !open)}
                      ><span>{@render found([file])}</span><Icon name="chevron" size={14} /></button
                    ></span
                  >
                {/if}
              </td>
              <td class="shops"><span>{@render shopList(file.shops)}</span></td>
              {@render counts(of([file]))}
              <td class="hash">{file.hash}</td>
            </tr>
            {#if open}
              {#each findings as line, n (n)}
                {@render finding(line.text, line.error, line.first, inset)}
              {/each}
              {#if findings.length > long}
                <tr class="finding">
                  <td colspan="6" class:inset>
                    <div class="line">
                      <span></span>
                      <span
                        ><button class="fold open" onclick={() => (opened[`${b}-${f}`] = false)}
                          >{words.hide}<Icon name="chevron" size={14} /></button
                        ></span
                      >
                    </div>
                  </td>
                  <td></td>
                </tr>
              {/if}
            {/if}
          </tbody>
        {/each}
      {/each}
      {#if !day || batches.length > 1}
        <tfoot>
          <tr class="total">
            <td>{words.columns.total}</td>
            <td class="shops"></td>
            {@render counts(all)}
            <td></td>
          </tr>
        </tfoot>
      {/if}
    </table>
  </div>
</SummaryCard>

<style>
  /* Set shares: one long name or many shops never push the numbers aside, and several shops take a
     line or two. */
  col.shops {
    width: 30%;
  }

  col.count {
    width: 1%;
  }

  col.hash {
    width: 8rem;
  }

  td.num,
  th.num {
    padding-left: 0.5rem;
    white-space: nowrap;
  }

  .shops {
    color: var(--text-muted);
  }

  /* The line of a file's errors and warnings, under its name (and its shops on a narrow card). */
  .found {
    display: block;
    white-space: nowrap;
  }

  /* A shop's name never breaks: two lines read as two shops. */
  .whole {
    white-space: nowrap;
  }

  .inputs {
    container: inputs / inline-size;
  }

  /* The column heads, and a batch's line over its files, kept at the top while the files scroll, under the
     screen's own top (`--bar`, its height) when it has one; their lines are the cells' own (shadows, not
     borders), so they move with them. `.inputs` makes this win over the card's rule for heads, whose
     border the table would draw where the heads were. */
  .inputs thead th {
    position: sticky;
    /* A pixel over the top, so at a scale such as 125 % no strip of a row shows above them. */
    top: calc(var(--bar, 0px) - 1px);
    z-index: 2;
    will-change: transform;
    border-bottom: none;
    background: var(--surface);
    /* The second shadow covers the hair a cell's fraction of a pixel leaves before the next. */
    box-shadow:
      inset 0 -1px 0 var(--border),
      1px 0 0 var(--surface);
  }

  /* Under the heads by their measured height, less their pixel over the top and one for the fraction
     a whole number of pixels leaves, so no strip of the rows shows between. */
  tr.batch > td {
    position: sticky;
    top: calc(var(--bar, 0px) + var(--head) - 2px);
    z-index: 1;
    /* Each cell on a layer of its own, so its rule at a fraction of a pixel is rounded alike in every
       cell, not a pixel lower from the counts on. */
    will-change: transform;
    border-bottom: none;
    background: var(--surface);
    box-shadow:
      inset 0 -1px 0 var(--border-soft),
      1px 0 0 var(--surface);
  }

  /* On a narrow card the shops stand under the file's name and their column folds away, so the name
     keeps its room. */
  .under-name {
    display: none;
  }

  @container inputs (width < 60rem) {
    col.shops {
      width: 0;
    }

    th.shops,
    td.shops {
      padding: 0;
    }

    th.shops > span,
    td.shops > span {
      display: none;
    }

    .under-name {
      display: block;
    }
  }

  .hash {
    color: var(--text-faint);
    font-family: var(--font-mono);
    font-size: 0.85rem;
  }

  .batch td,
  .total td {
    font-weight: 600;
  }

  .total td {
    border-top: 1px solid var(--border);
    border-bottom: none;
  }

  tr td.inset {
    padding-left: 1.75rem;
  }

  /* No order combined and no page left out is faint and plain, on any row, a bold one too. */
  .batch td.none,
  .total td.none,
  .none {
    color: var(--text-faint);
    font-weight: 400;
  }

  /* A file's errors and warnings read as part of its row: one rule under the whole file, drawn in its
     last row (a shadow, as the batch's line), so the batch's cells that stay in view never cover it. */
  tbody.file > tr:last-child > td {
    box-shadow: inset 0 -1px 0 var(--border-soft);
  }

  tbody.file td {
    border-bottom: none;
  }

  /* Close under the file, on its own left edge, as its count line. */
  tr.finding td {
    padding-top: 0;
  }

  /* The word in a column of its own, so every message, and its wrapped lines, start on one edge. A
     message runs about as far as the File column (a line of the usual length fits on one) and may run
     under the cells beside it, empty on its row, rather than wrap word by word. */
  .line {
    display: grid;
    grid-template-columns: 4.5rem 1fr;
    max-width: 33rem;
    text-wrap: pretty;
  }

  .flag-warning,
  .flag-error {
    font-weight: 600;
  }

  .flag-warning {
    color: var(--warn);
  }

  .flag-error {
    color: var(--danger);
  }

  /* A file's count of errors and warnings opens them: its words and a chevron that turns when open. */
  .fold {
    display: inline-flex;
    align-items: center;
    gap: 0.15rem;
    padding: 0;
    border: none;
    background: none;
    /* As the Day screen's links that open a list; the counts keep their red and amber. */
    color: var(--link);
    font: inherit;
    cursor: pointer;
  }

  .fold:hover {
    text-decoration: underline;
  }

  .fold :global(svg) {
    color: inherit;
    transform: rotate(90deg);
    transition: transform 0.1s;
  }

  .fold.open :global(svg) {
    transform: rotate(-90deg);
  }

</style>
