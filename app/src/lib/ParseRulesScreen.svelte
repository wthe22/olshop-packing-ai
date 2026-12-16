<script lang="ts">
  // Parse rules (parse-rules.md): every part of the data folder's `parser.toml` as groups of rows,
  // as Settings shows its own: the couriers with **Change** and **Add** and the images that are not
  // couriers with **Forget**; the Order ID, the ship-by captions and the packing-list words, each
  // list with **Change**. Read each time the page opens; read-only, every button is off.
  import { texts } from "../texts";
  import type { Courier } from "./api/couriers";
  import type { ListKind } from "./api/parseRules";
  import { access } from "./readOnly.svelte";
  import { asksOf, ParseRulesPage } from "./parseRulesPage.svelte";
  import CourierForm from "./CourierForm.svelte";
  import Dialog from "./Dialog.svelte";
  import ListForm from "./ListForm.svelte";

  const t = texts.parseRules;
  const courierWords = texts.couriers;
  const page = new ParseRulesPage();

  $effect(() => {
    void page.load();
  });

  // The line under a courier's name: its form, caption, words and logos, joined by " · ".
  function clues(courier: Courier): string[] {
    const parts: string[] = [];
    if (courier.tracking_caption !== null) parts.push(t.readAfter(courier.tracking_caption));
    if (courier.text.length > 0) parts.push(t.prints(courier.text));
    if (courier.logos > 0) parts.push(t.logos(courier.logos));
    return parts;
  }

  // The rows of the lists: the group's heading, then each row's name, list and form.
  const lists = $derived.by(() => {
    const rules = page.rules;
    if (rules === null) return [];
    const captioned = rules.order_id_captioned.map((pair) => `${pair.caption} ${pair.form}`);
    const rows: { group: string; rows: { name: string; kind: ListKind; shown: string[]; mono: boolean }[] }[] = [
      {
        group: t.orderId,
        rows: [
          { name: t.anywhere, kind: "order_id_forms", shown: rules.order_id_forms, mono: true },
          { name: t.afterCaption, kind: "order_id_captioned", shown: captioned, mono: true },
        ],
      },
      { group: t.shipBy, rows: [{ name: t.readAfterRow, kind: "ship_by", shown: rules.ship_by, mono: false }] },
      {
        group: t.packingList,
        rows: [{ name: t.pagesThatPrint, kind: "packing_list", shown: rules.packing_list, mono: false }],
      },
    ];
    return rows;
  });
</script>

<div class="rules">
  {#if page.error}<p class="error">{page.error}</p>{/if}
  {#if page.rules}
    <section>
      <h3>{t.couriers}</h3>
      <div class="group">
        {#each page.rules.couriers as courier (courier.code)}
          <div class="row">
            <div class="what">
              <span class="name">{courier.name}</span>
              <span class="line">
                {#if courier.tracking_id !== null}<span class="path">{courier.tracking_id}</span>{:else}<span
                    class="hint">{t.noForm}</span
                  >{/if}{#each clues(courier) as part (part)}<span class="hint">{` · ${part}`}</span>{/each}
              </span>
            </div>
            <button disabled={access.readOnly} onclick={() => (page.editing = courier.code)}>{t.change}</button>
          </div>
        {/each}
        {#if page.rules.not_couriers > 0}
          <div class="row">
            <div class="what">
              <span class="name">{t.notCouriers(page.rules.not_couriers)}</span>
              <span class="hint">{t.notCouriersHint}</span>
            </div>
            <button disabled={access.readOnly} onclick={page.forgetNotCouriers}>{t.forget}</button>
          </div>
        {/if}
        <div class="row">
          <span class="what hint">{t.couriersHint}</span>
          <button disabled={access.readOnly} onclick={() => (page.editing = "new")}>{t.add}</button>
        </div>
      </div>
    </section>

    {#each lists as list (list.group)}
      <section>
        <h3>{list.group}</h3>
        <div class="group">
          {#each list.rows as row (row.kind)}
            <div class="row">
              <div class="what">
                <span class="name">{row.name}</span>
                {#if row.shown.length === 0}
                  <span class="hint">{t.none}</span>
                {:else}
                  <span class:path={row.mono} class:hint={!row.mono}>{row.shown.join(" · ")}</span>
                {/if}
              </div>
              <button disabled={access.readOnly} onclick={() => (page.list = row.kind)}>{t.change}</button>
            </div>
          {/each}
        </div>
      </section>
    {/each}
  {/if}
</div>

{#if page.editing !== null}
  {@const courier = page.courier}
  <Dialog title={courier === null ? courierWords.newTitle : courierWords.changeTitle(courier.name)} width="38rem">
    <CourierForm
      name={courier?.name ?? ""}
      form={courier?.tracking_id ?? null}
      caption={courier?.tracking_caption ?? null}
      printed={courier?.text ?? []}
      full
      asks={asksOf(courier)}
      submit={courierWords.save}
      cancel={courierWords.cancel}
      onSubmit={page.saveCourier}
      onCancel={() => (page.editing = null)}
    >
      {#snippet more()}
        {#if courier !== null && courier.logos > 0}
          <div class="logos">
            <span class="label">{courierWords.logos}</span>
            <span class="count">{courier.logos}</span>
            <button type="button" onclick={() => page.forgetLogos(courier)}>{courierWords.forget}</button>
          </div>
        {/if}
      {/snippet}
      {#snippet left()}
        {#if courier !== null}
          <button
            type="button"
            disabled={courier.picked_by !== null}
            title={courier.picked_by === null ? undefined : courierWords.picked(courier.picked_by)}
            onclick={() => page.deleteCourier(courier)}>{courierWords.delete}</button
          >
        {/if}
      {/snippet}
    </CourierForm>
  </Dialog>
{/if}

{#if page.list !== null && page.rules}
  {@const kind = page.list}
  <Dialog title={t.lists[kind].title} width="34rem">
    <ListForm
      {kind}
      words={kind === "order_id_forms"
        ? page.rules.order_id_forms
        : kind === "ship_by"
          ? page.rules.ship_by
          : page.rules.packing_list}
      pairs={page.rules.order_id_captioned}
      onSubmit={page.saveList}
      onCancel={() => (page.list = null)}
    />
  </Dialog>
{/if}

<style>
  .rules {
    display: flex;
    flex-direction: column;
    gap: 1.6rem;
    padding-bottom: 0.5rem;
  }

  h3 {
    margin: 0 0 0.5rem;
    color: var(--text-muted);
    font-size: 0.8rem;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  /* A group of rows: one box, a line between rows, as Settings' groups. */
  .group {
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.6rem 1rem;
  }

  .row + .row {
    border-top: 1px solid var(--border-soft);
  }

  .what {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .name {
    font-weight: 600;
  }

  .hint {
    color: var(--text-muted);
    font-size: 0.9rem;
  }

  .path {
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: 0.88rem;
    overflow-wrap: anywhere;
  }

  .logos {
    display: grid;
    grid-template-columns: 7rem auto 1fr;
    align-items: center;
    gap: 0.75rem;
    justify-items: start;
  }

  .count {
    font-variant-numeric: tabular-nums;
  }
</style>
