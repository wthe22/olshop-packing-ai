<script lang="ts">
  // Parse rules (parse-rules.md): every part of the data folder's `parser.toml`, a tab each. The
  // couriers and the label profiles are tables with **Change** and **+ New**, whose forms open in
  // place of the table, never over the page; the images that are not couriers have **Forget**; the
  // Order ID, the ship-by date and the packing-list words are edited in place. Read each time the page
  // opens; read-only, the tabs work and every other button is off.
  import { texts } from "../texts";
  import type { ListKind } from "./api/parseRules";
  import { access } from "./readOnly.svelte";
  import { ParseRulesPage, tabs, type Tab } from "./parseRulesPage.svelte";
  import CourierForm from "./CourierForm.svelte";
  import Icon from "./Icon.svelte";
  import ListForm from "./ListForm.svelte";
  import ProfileForm from "./ProfileForm.svelte";

  const t = texts.parseRules;
  const courierWords = texts.couriers;
  const profileWords = texts.profiles;
  const page = new ParseRulesPage();

  $effect(() => {
    void page.load();
  });

  const names: Record<Tab, string> = {
    couriers: t.couriers,
    profiles: t.profiles,
    order_id: t.orderId,
    ship_by: t.shipBy,
    packing_list: t.packingList,
  };
  const hints: Record<Tab, string> = {
    couriers: t.couriersHint,
    profiles: t.profilesHint,
    order_id: t.lists.order_id.hint,
    ship_by: t.lists.ship_by.hint,
    packing_list: t.lists.packing_list.hint,
  };
</script>

<div class="rules">
  <div class="segmented" role="tablist" aria-label={t.title}>
    {#each tabs as tab (tab)}
      <button role="tab" aria-selected={page.tab === tab} class:chosen={page.tab === tab} onclick={() => page.go(tab)}
        >{names[tab]}</button
      >
    {/each}
  </div>
  {#if page.error}<p class="error">{page.error}</p>{/if}

  {#if page.rules}
    {@const rules = page.rules}
    {#if page.editing !== null && page.tab === "couriers"}
      <h3>{page.courier?.name ?? t.newCourier}</h3>
    {:else if page.profile !== null && page.tab === "profiles"}
      <h3>{page.profile.name ?? t.newProfile}</h3>
    {:else}
      <p class="hint">{hints[page.tab]}</p>
    {/if}

    {#if page.tab === "couriers"}
      {#if page.editing !== null}
        {@const courier = page.courier}
        {#key page.editing}
          <CourierForm
            page
            name={courier?.name ?? ""}
            asks={courier === null ? "optional" : "none"}
            submit={courierWords.save}
            cancel={courierWords.cancel}
            bind:dirty={page.dirty}
            onSubmit={page.saveCourier}
            onCancel={page.close}
          >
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
        {/key}
      {:else}
        <div class="card">
          <table>
            <thead>
              <tr><th>{t.courierHead}</th><th>{t.profilesHead}</th><th></th></tr>
            </thead>
            <tbody>
              {#each rules.couriers as courier (courier.code)}
                {@const named = page.profilesOf(courier.code)}
                <tr>
                  <td class="name">{courier.name}</td>
                  <td class="wide">
                    {#each named as profile (profile.name)}<span
                        class="chip"
                        class:off={!profile.enabled}
                        title={profile.enabled ? undefined : t.disabled}>{profile.name}</span
                      >{:else}<span class="muted">{t.none}</span>{/each}
                  </td>
                  <td class="action">
                    <button disabled={access.readOnly} onclick={() => (page.editing = courier.code)}>{t.change}</button>
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
          <div class="card-foot">
            <button class="ghost" disabled={access.readOnly} onclick={() => (page.editing = "new")}
              ><Icon name="plus" size={16} />{t.newCourier}</button
            >
          </div>
        </div>
      {/if}
    {:else if page.tab === "profiles"}
      {#if page.profile !== null}
        {@const profile = page.shownProfile}
        {#if profile !== null}
          {#key page.profile}
            <ProfileForm
              {profile}
              couriers={rules.couriers}
              bind:dirty={page.dirty}
              onSubmit={page.saveProfile}
              onCancel={page.close}
            >
              {#snippet left()}
                {#if page.profile?.name}
                  {@const name = page.profile.name}
                  <button type="button" onclick={() => page.deleteProfile(name)}>{profileWords.delete}</button>
                {/if}
              {/snippet}
            </ProfileForm>
          {/key}
        {/if}
      {:else}
        <div class="card">
          <table>
            <thead>
              <tr><th>{t.profileHead}</th><th>{t.courierHead}</th><th></th></tr>
            </thead>
            <tbody>
              {#each page.byCourier() as profile (profile.name)}
                <tr class:off={!profile.enabled}>
                  <td class="name"
                    >{profile.name}{#if !profile.enabled}<span class="tag">{t.disabled}</span>{/if}</td
                  >
                  <td class="wide">{page.courierName(profile.courier_code)}</td>
                  <td class="action">
                    <button disabled={access.readOnly} onclick={() => (page.profile = { name: profile.name })}
                      >{t.change}</button
                    >
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
          <div class="card-foot">
            <button
              class="ghost"
              disabled={access.readOnly || rules.couriers.length === 0}
              onclick={() => (page.profile = { name: null })}><Icon name="plus" size={16} />{t.newProfile}</button
            >
          </div>
        </div>
        {#if rules.not_couriers > 0}
          <div class="card row">
            <div class="what">
              <span class="strong">{t.notCouriers(rules.not_couriers)}</span>
              <span class="muted">{t.notCouriersHint}</span>
            </div>
            <button disabled={access.readOnly} onclick={page.forgetNotCouriers}>{t.forget}</button>
          </div>
        {/if}
      {/if}
    {:else}
      {@const kind = page.tab as ListKind}
      {#key `${kind} ${page.listDrawn}`}
        <ListForm
          {kind}
          words={rules.packing_list}
          orderIds={rules.order_ids}
          shipBy={rules.ship_by}
          bind:dirty={page.dirty}
          onSubmit={page.saveList}
          onCancel={page.close}
        />
      {/key}
    {/if}
  {/if}
</div>

<style>
  .rules {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    min-height: 100%;
  }

  .segmented {
    align-self: flex-start;
  }

  .hint {
    margin: 0;
    color: var(--text-muted);
    font-size: 0.9rem;
  }

  /* What the form below is open for, in the hint's place. */
  h3 {
    margin: 0;
    font-size: 1rem;
    font-weight: 600;
  }

  .error {
    margin: 0;
  }

  /* A table in one box, as Check data and Cleanup. */
  .card {
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  /* The column heads of the Plan screen. */
  th {
    padding: 0.4rem 1rem;
    border-bottom: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-align: left;
    text-transform: uppercase;
  }

  th:first-child {
    border-top-left-radius: var(--radius-lg);
  }

  th:last-child {
    border-top-right-radius: var(--radius-lg);
  }

  td {
    padding: 0.3rem 1rem;
    border-top: 1px solid var(--border-soft);
  }

  tbody tr:first-child td {
    border-top: none;
  }

  tbody tr:hover td {
    background: var(--surface-hover);
  }

  /* The name is what the eye looks for: kept on one line, its column as wide as the longest. */
  td.name {
    font-weight: 600;
    white-space: nowrap;
  }

  /* The second column takes the free width, so the buttons stand in one line at the right. */
  td.wide {
    width: 100%;
  }

  td.action {
    text-align: right;
    white-space: nowrap;
  }

  .muted,
  tr.off td {
    color: var(--text-faint);
  }

  /* A profile's name in a courier's row, a box each, so a comma in a name reads as part of it. */
  .chip {
    display: inline-block;
    margin: 0.1rem 0.35rem 0.1rem 0;
    padding: 0 0.45rem;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface-2);
  }

  /* A profile that is off: greyed, *Disabled* on hover and beside it on its own tab. */
  .chip.off {
    border-style: dashed;
    background: none;
    color: var(--text-faint);
  }

  /* A profile that is off: the state plainly, beside its name. */
  .tag {
    margin-left: 0.5rem;
    padding: 0 0.4rem;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text-muted);
    font-size: 0.8rem;
    font-weight: 400;
  }

  .card-foot {
    padding: 0.4rem 0.6rem;
    border-top: 1px solid var(--border-soft);
    border-radius: 0 0 var(--radius-lg) var(--radius-lg);
    background: var(--surface-2);
  }

  /* One setting: its name and line at the left, its button at the right, as Settings' rows. */
  .row {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.6rem 1rem;
  }

  .what {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .strong {
    font-weight: 600;
  }

  .what .muted {
    color: var(--text-muted);
    font-size: 0.9rem;
  }
</style>
