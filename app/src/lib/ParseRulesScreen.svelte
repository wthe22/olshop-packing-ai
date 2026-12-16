<script lang="ts">
  // Parse rules (parse-rules.md): every part of the data folder's `parser.toml` as groups of rows,
  // as Settings shows its own: the couriers and the label profiles, each with **Change** and
  // **Add**, and the images that are not couriers with **Forget**; the Order ID, the ship-by date and
  // the packing-list words, each list with **Change**. Read each time the page opens; read-only,
  // every button is off.
  import { texts } from "../texts";
  import type { ListKind, Profile } from "./api/parseRules";
  import { access } from "./readOnly.svelte";
  import { ParseRulesPage } from "./parseRulesPage.svelte";
  import CourierForm from "./CourierForm.svelte";
  import Dialog from "./Dialog.svelte";
  import ListForm from "./ListForm.svelte";
  import ProfileForm from "./ProfileForm.svelte";

  const t = texts.parseRules;
  const courierWords = texts.couriers;
  const profileWords = texts.profiles;
  const page = new ParseRulesPage();

  $effect(() => {
    void page.load();
  });

  // A rule as one line: the words it is read after, then its pattern.
  const rule = (caption: string, value: string) => (caption === "" ? value : `${caption} ${value}`);

  // A profile's tracking IDs as one line, each *after* its caption.
  const trackingIds = (profile: Profile) =>
    profile.tracking_ids.map((one) => rule(one.caption === "" ? "" : t.after(one.caption), one.pattern)).join(" · ");

  // The line under a profile's name: its courier, how its tracking IDs are read, its keywords and its
  // logos, joined by " · ".
  function clues(profile: Profile): string[] {
    const parts = [page.courierName(profile.courier_code)];
    if (profile.keywords.length > 0) parts.push(t.keywords(profile.keywords));
    if (profile.logos.length > 0) parts.push(t.logos(profile.logos.length));
    return parts;
  }

  // The rows of the lists: the group's heading, then its row's name, list and kind.
  const lists = $derived.by(() => {
    const rules = page.rules;
    if (rules === null) return [];
    const rows: { group: string; name: string; kind: ListKind; shown: string[]; mono: boolean }[] = [
      {
        group: t.orderId,
        name: t.triedInOrder,
        kind: "order_id",
        shown: rules.order_ids.map((one) => rule(one.caption, one.pattern)),
        mono: true,
      },
      {
        group: t.shipBy,
        name: t.triedInOrder,
        kind: "ship_by",
        shown: rules.ship_by.map((one) => rule(one.caption, one.format)),
        mono: true,
      },
      { group: t.packingList, name: t.pagesThatPrint, kind: "packing_list", shown: rules.packing_list, mono: false },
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
              <span class="hint">{t.profileCount(page.profilesOf(courier.code))}</span>
            </div>
            <button disabled={access.readOnly} onclick={() => (page.editing = courier.code)}>{t.change}</button>
          </div>
        {/each}
        <div class="row">
          <span class="what hint">{t.couriersHint}</span>
          <button disabled={access.readOnly} onclick={() => (page.editing = "new")}>{t.add}</button>
        </div>
      </div>
    </section>

    <section>
      <h3>{t.profiles}</h3>
      <div class="group">
        {#each page.rules.profiles as profile (profile.name)}
          <div class="row">
            <div class="what">
              <span class="name">{profile.name}{#if !profile.enabled}<span class="off">{t.off}</span>{/if}</span>
              <span class="line">
                {#if profile.tracking_ids.length === 0}<span class="hint">{t.noForm}</span>{:else}<span class="path"
                    >{trackingIds(profile)}</span
                  >{/if}{#each clues(profile) as part (part)}<span class="hint">{` · ${part}`}</span>{/each}
              </span>
            </div>
            <button disabled={access.readOnly} onclick={() => (page.profile = { name: profile.name })}>{t.change}</button>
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
          <span class="what hint">{t.profilesHint}</span>
          <button
            disabled={access.readOnly || page.rules.couriers.length === 0}
            onclick={() => (page.profile = { name: null })}>{t.add}</button
          >
        </div>
      </div>
    </section>

    {#each lists as list (list.group)}
      <section>
        <h3>{list.group}</h3>
        <div class="group">
          <div class="row">
            <div class="what">
              <span class="name">{list.name}</span>
              {#if list.shown.length === 0}
                <span class="hint">{t.none}</span>
              {:else}
                <span class:path={list.mono} class:hint={!list.mono}>{list.shown.join(" · ")}</span>
              {/if}
            </div>
            <button disabled={access.readOnly} onclick={() => (page.list = list.kind)}>{t.change}</button>
          </div>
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
      asks={courier === null ? "optional" : "none"}
      submit={courierWords.save}
      cancel={courierWords.cancel}
      onSubmit={page.saveCourier}
      onCancel={() => (page.editing = null)}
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
  </Dialog>
{/if}

{#if page.profile !== null && page.rules}
  {@const profile = page.shownProfile}
  {#if profile !== null}
    <Dialog
      title={page.profile.name === null ? profileWords.newTitle : profileWords.changeTitle(profile.name)}
      width="46rem"
    >
      <ProfileForm
        {profile}
        couriers={page.rules.couriers}
        onSubmit={page.saveProfile}
        onCancel={() => (page.profile = null)}
      >
        {#snippet left()}
          {#if page.profile?.name}
            {@const name = page.profile.name}
            <button type="button" onclick={() => page.deleteProfile(name)}>{profileWords.delete}</button>
          {/if}
        {/snippet}
      </ProfileForm>
    </Dialog>
  {/if}
{/if}

{#if page.list !== null && page.rules}
  {@const kind = page.list}
  <Dialog title={t.lists[kind].title} width="46rem">
    <ListForm
      {kind}
      words={page.rules.packing_list}
      orderIds={page.rules.order_ids}
      shipBy={page.rules.ship_by}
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

  /* A profile that is off: the state plainly, beside its name. */
  .off {
    margin-left: 0.5rem;
    padding: 0 0.4rem;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text-muted);
    font-size: 0.8rem;
    font-weight: 400;
  }
</style>
