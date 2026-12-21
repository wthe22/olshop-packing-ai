<script lang="ts">
  // Parse rules (parse-rules.md): every part of the data folder's `parser.toml`, and the separators of
  // item names, a tab each. The
  // couriers and the label profiles are viewed as tables, their text free to select and copy, or
  // edited (**View** / **Edit** over them): a form in the table's place, never over the page, with
  // the list of them beside it to open another in one press. A viewed table has no button: adding is
  // in **Edit** (a courier's **+** in the list, **+ New courier** under it). The images that are not
  // couriers are counted under the profiles and edited from the end of their list; the Order ID, the
  // ship-by date and the packing-list words are edited in place. The tabs and **View** / **Edit** stay
  // in view while the page scrolls. Read each time the page opens; read-only, the tabs work and nothing
  // else opens.
  import { texts } from "../texts";
  import type { ListKind } from "./api/parseRules";
  import { access } from "./readOnly.svelte";
  import { ParseRulesPage, tabs, type Tab } from "./parseRulesPage.svelte";
  import CourierForm from "./CourierForm.svelte";
  import Icon from "./Icon.svelte";
  import ListForm from "./ListForm.svelte";
  import ProfileForm from "./ProfileForm.svelte";
  import PickList from "./PickList.svelte";
  import ProfilesTable from "./ProfilesTable.svelte";

  const t = texts.parseRules;
  const courierWords = texts.couriers;
  const profileWords = texts.profiles;
  // The separators of item names were written.
  let { onItemNames = () => {} }: { onItemNames?: () => void } = $props();
  const page = new ParseRulesPage(() => onItemNames());
  // The height of the bar of tabs, under which the list beside a form and the table's heads stay.
  let bar = $state(0);

  $effect(() => {
    void page.load();
  });

  const names: Record<Tab, string> = {
    couriers: t.couriers,
    profiles: t.profiles,
    order_id: t.orderId,
    ship_by: t.shipBy,
    packing_list: t.packingList,
    item_names: t.itemNames,
  };
  // The tabs viewed or edited; the lists are always their forms.
  const tables: Tab[] = ["couriers", "profiles"];

  const hints: Record<Tab, string> = {
    couriers: t.couriersHint,
    profiles: t.profilesHint,
    order_id: t.lists.order_id.hint,
    ship_by: t.lists.ship_by.hint,
    packing_list: t.lists.packing_list.hint,
    item_names: t.lists.item_names.hint,
  };
</script>

<div class="rules" style:--bar={bar > 0 ? `${bar}px` : null}>
  <div class="top" bind:offsetHeight={bar}>
    <div class="segmented" role="tablist" aria-label={t.title}>
      {#each tabs as tab (tab)}
        <button role="tab" aria-selected={page.tab === tab} class:chosen={page.tab === tab} onclick={() => page.go(tab)}
          >{names[tab]}</button
        >
      {/each}
    </div>
    {#if tables.includes(page.tab)}
      <div class="segmented" role="radiogroup" aria-label={t.mode}>
        <button role="radio" aria-checked={page.mode === "view"} class:chosen={page.mode === "view"} onclick={() => page.setMode("view")}
          >{t.view}</button
        >
        <button
          role="radio"
          aria-checked={page.mode === "edit"}
          class:chosen={page.mode === "edit"}
          disabled={access.readOnly}
          onclick={() => page.setMode("edit")}>{t.edit}</button
        >
      </div>
    {/if}
  </div>
  {#if page.error}<p class="error">{page.error}</p>{/if}

  {#if page.rules}
    {@const rules = page.rules}
    {#if page.editing !== null && page.tab === "couriers"}
      <h3>{page.courier?.name ?? t.newCourier}</h3>
    {:else if page.profile !== null && page.tab === "profiles"}
      <h3>{page.profileTitle}</h3>
    {:else if page.notCouriers && page.tab === "profiles"}
      <h3>{t.notCouriersItem}</h3>
    {:else}
      <p class="hint">{hints[page.tab]}</p>
    {/if}

    {#if page.tab === "couriers"}
      {#if page.editing !== null}
        {@const courier = page.courier}
        <div class="split">
          <PickList
            label={t.couriers}
            groups={page.courierGroups}
            open={page.editing === "new" ? null : page.editing}
            addLabel={t.newCourier}
            onPick={page.openCourier}
          >
            {#snippet foot()}
              <button class="ghost" onclick={() => page.openCourier("new")}
                ><Icon name="plus" size={16} />{t.newCourier}</button
              >
            {/snippet}
          </PickList>
          {#key `${page.editing} ${page.drawn}`}
            <CourierForm
              page
              name={courier?.name ?? ""}
              code={courier?.code ?? null}
              taken={page.codes}
              asks="none"
              submit={courierWords.save}
              cancel={courierWords.cancel}
              bind:dirty={page.dirty}
              onSubmit={page.saveCourier}
              onCancel={() => page.setMode("view")}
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
        </div>
      {:else}
        <div class="card">
          <table>
            <thead>
              <tr><th>{t.courierHead}</th><th>{courierWords.courierId}</th><th>{t.profilesHead}</th></tr>
            </thead>
            <tbody>
              {#each rules.couriers as courier (courier.code)}
                {@const named = page.profilesOf(courier.code)}
                <tr>
                  <td class="name">{courier.name}</td>
                  <td class="id"><code>{courier.code}</code></td>
                  <td class="wide">
                    {#each named as profile (profile.name)}<span
                        class="chip"
                        class:off={!profile.enabled}
                        title={profile.enabled ? undefined : t.disabled}>{profile.name}</span
                      >{:else}<span class="muted">{t.none}</span>{/each}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    {:else if page.tab === "profiles"}
      {#if page.profile !== null || page.notCouriers}
        {@const open = page.profile}
        {@const profile = page.shownProfile}
        <div class="split">
          <PickList
            label={t.profiles}
            groups={page.profileGroups}
            open={page.profileOpen}
            addLabel={t.addProfile}
            readOnly={access.readOnly}
            onPick={page.pickProfile}
          />
          <div>
            {#if page.notCouriers}
              {#key page.drawn}
                <ListForm
                  kind="not_courier"
                  logos={rules.not_couriers}
                  targets={page.logoTargets(null)}
                  onMove={page.moveLogo}
                  bind:dirty={page.dirty}
                  onSubmit={page.saveList}
                  onReset={page.resetList}
                  onLeave={() => page.setMode("view")}
                />
              {/key}
            {:else if open !== null && profile !== null}
              {#key `${open.courier} ${open.name} ${page.drawn}`}
                <ProfileForm
                  {profile}
                  fresh={open.name === null}
                  targets={open.name === null ? [] : page.logoTargets({ courier: open.courier, name: open.name })}
                  onMove={page.moveLogo}
                  couriers={rules.couriers}
                  bind:dirty={page.dirty}
                  onSubmit={page.saveProfile}
                  onLeave={() => page.setMode("view")}
                >
                  {#snippet left()}
                    {#if open.name !== null}
                      {@const name = open.name}
                      <button type="button" onclick={() => page.deleteProfile(open.courier, name)}
                        >{profileWords.delete}</button
                      >
                    {/if}
                  {/snippet}
                </ProfileForm>
              {/key}
            {/if}
          </div>
        </div>
      {:else}
        <ProfilesTable {rules} onCouriers={() => void page.go("couriers")} />
        <div class="card row">
          <div class="what">
            <span class="strong">{t.notCouriers(rules.not_couriers.length)}</span>
            <span class="muted">{t.notCouriersHint}</span>
          </div>
        </div>
      {/if}
    {:else}
      {@const kind = page.tab as ListKind | "item_names"}
      {#key `${kind} ${page.drawn}`}
        <ListForm
          {kind}
          words={kind === "item_names" ? page.separators : rules.packing_list}
          orderIds={rules.order_ids}
          shipBy={rules.ship_by}
          bind:dirty={page.dirty}
          onSubmit={page.saveList}
          onReset={page.resetList}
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

  /* The tabs at the left, **View** / **Edit** at the right, kept in view at the top of the page's
     scroll box (whose padding is 1rem 1.25rem), over what scrolls under them; as far from the line
     under them as before. */
  .top {
    position: sticky;
    top: -1rem;
    z-index: 3;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    margin: -1rem -1.25rem -0.5rem;
    padding: 1rem 1.25rem 0.5rem;
    background: var(--bg);
  }

  /* A form beside the list of every courier or profile: the page scrolls, the list stays in view
     beside it and the form's foot band at the bottom. */
  .split {
    display: grid;
    grid-template-columns: minmax(12rem, 18rem) minmax(0, 1fr);
    align-items: start;
    gap: 1rem;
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

  /* The name is what the eye looks for: kept on one line, its column as wide as the longest. */
  td.name {
    font-weight: 600;
    white-space: nowrap;
  }

  /* The ID, as written in the file and in a sort rule's text: on one line, as wide as the longest. */
  td.id {
    white-space: nowrap;
  }

  /* The last column takes the free width. */
  td.wide {
    width: 100%;
  }

  .muted {
    color: var(--text-faint);
  }

  /* *None* in a chip's place takes a chip's height, so every row stands alike. */
  .wide .muted {
    display: inline-block;
    margin: 0.1rem 0;
    border: 1px solid transparent;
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

  /* A profile that is off: greyed, *Disabled* on hover and beside its name on its own tab. */
  .chip.off {
    border-style: dashed;
    background: none;
    color: var(--text-faint);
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
