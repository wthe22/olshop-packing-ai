<script lang="ts">
  // The Label profiles tab's table (parse-rules.md): each courier a row of its own with its profiles
  // indented under it, so they compare column by column: how the tracking ID is read (the words it is
  // read after, then its pattern as code), the keywords and how many logos. Its text is there to read
  // and copy, with no button: a row opens nothing, and profiles are added in **Edit**. A courier's row
  // stays under the column heads while its profiles scroll. The columns have set shares of the width,
  // so they stand alike whatever the text.
  import { courierProfiles, type ParseRules } from "./api/parseRules";
  import { texts } from "../texts";

  let {
    rules,
    onCouriers,
  }: {
    rules: ParseRules;
    // The Couriers tab opened, from the line that says there is no courier yet.
    onCouriers: () => void;
  } = $props();

  const t = texts.parseRules;
  const of = (code: string) => courierProfiles(rules, code);
</script>

<div class="card">
  <table>
    <colgroup>
      <col class="profile-col" />
      <col class="ids-col" />
      <col />
      <col class="num-col" />
    </colgroup>
    <thead>
      <tr>
        <th>{t.profileHead}</th>
        <th>{t.trackingHead}</th>
        <th>{t.keywordsHead}</th>
        <th class="num">{t.logosHead}</th>
      </tr>
    </thead>
    {#each rules.couriers as courier (courier.code)}
      {@const list = of(courier.code)}
      <tbody>
        <tr class="courier">
          <th scope="rowgroup" colspan="4"
            >{courier.name}{#if list.length === 0}<span class="none">{t.noProfile}</span>{/if}</th
          >
        </tr>
        {#each list as profile (profile.name)}
          <tr class="profile" class:off={!profile.enabled}>
            <td class="name">
              {profile.name}{#if !profile.enabled}<span class="off-tag">{t.disabled}</span>{/if}
            </td>
            <td class="ids">
              {#each profile.tracking_ids as rule, at (at)}
                <div title={rule.description || undefined}>
                  {#if rule.caption}<span class="caption">{rule.caption}:</span>{/if}<code>{rule.pattern}</code>
                </div>
              {:else}
                <span class="muted">{t.none}</span>
              {/each}
            </td>
            <td>
              {#each profile.keywords as word (word)}<span class="chip">{word}</span>{:else}<span class="muted"
                  >{t.none}</span
                >{/each}
            </td>
            <td class="num" class:muted={profile.logos.length === 0}>{profile.logos.length}</td>
          </tr>
        {/each}
      </tbody>
    {:else}
      <tbody>
        <tr
          ><td class="muted" colspan="4"
            >{t.noCouriers} <button class="link" onclick={onCouriers}>{t.noCouriersLink}</button>.</td
          ></tr
        >
      </tbody>
    {/each}
  </table>
</div>

<style>
  /* A word of the line that opens a tab. */
  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--link);
    font: inherit;
    cursor: pointer;
  }

  .link:hover {
    text-decoration: underline;
  }

  /* A table in one box, as Check data and Cleanup. */
  .card {
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  /* The column heads' height, so a courier's row stops right under them. */
  table {
    --head: 2rem;
    width: 100%;
    table-layout: fixed;
    /* Each cell draws its own lines: a courier's row, kept in view, never paints over its neighbour's. */
    border-collapse: separate;
    border-spacing: 0;
  }

  /* Set shares, the keywords taking the rest: the name, how the tracking ID is read, then the count. */
  /* Never narrower than a name with its *Disabled* tag, on the small screen too. */
  .profile-col {
    width: max(22%, 17rem);
  }

  .ids-col {
    width: 38%;
  }

  .num-col {
    width: 6.5rem;
  }

  /* The column heads of the Plan screen, kept in view at the top of the page's scroll box (whose
     padding is 1rem), under the page's bar (`--bar`, its height) when it has one. */
  thead th {
    position: sticky;
    top: calc(var(--bar, 0px) - 1rem);
    z-index: 2;
    box-sizing: border-box;
    height: var(--head);
    padding: 0.4rem 1rem;
    border-bottom: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-align: left;
    text-transform: uppercase;
    white-space: nowrap;
  }

  thead th:first-child {
    border-top-left-radius: var(--radius-lg);
  }

  thead th:last-child {
    border-top-right-radius: var(--radius-lg);
  }

  thead th.num {
    text-align: right;
  }

  td {
    padding: 0.3rem 1rem;
    border-top: 1px solid var(--border-soft);
    vertical-align: baseline;
  }

  /* A courier's row: its name in bold over its profiles, a stronger line above it, kept under the
     column heads while its profiles scroll. Its lines, the strong one above and the soft one under, are
     the cells' own (shadows, not borders), so they are drawn whole and move with them. */
  tr.courier > * {
    position: sticky;
    top: calc(var(--bar, 0px) + var(--head) - 1rem);
    z-index: 1;
    padding: 0.45rem 1rem 0.2rem;
    border-top: none;
    box-shadow:
      inset 0 1px 0 var(--border-strong),
      inset 0 -1px 0 var(--border-soft);
    background: var(--surface);
    font-weight: 600;
    text-align: left;
  }

  tbody:first-of-type tr.courier > * {
    box-shadow: inset 0 -1px 0 var(--border-soft);
  }

  tr.courier + tr > td {
    border-top: none;
  }

  /* *No label profile* beside a courier none names. */
  .none {
    margin-left: 0.75rem;
    color: var(--text-faint);
    font-weight: 400;
  }

  /* In its share of the width a long name wraps, never runs into the next column. */
  td.name {
    padding-left: 2.5rem;
    overflow-wrap: anywhere;
  }

  /* A tracking ID as it is read: the words it comes after, then the pattern as code. */
  .ids div {
    overflow-wrap: anywhere;
  }

  .ids div + div {
    margin-top: 0.15rem;
  }

  .caption {
    margin-right: 0.4rem;
    color: var(--text-muted);
  }

  /* A pattern too long for its column breaks inside its box, each line boxed. */
  code {
    -webkit-box-decoration-break: clone;
    box-decoration-break: clone;
    padding: 0.05rem 0.35rem;
    border: 1px solid var(--border-soft);
    border-radius: var(--radius);
    background: var(--surface-2);
    font-family: var(--font-mono);
    font-size: 0.88em;
  }

  /* A keyword, a box each, so a space or comma in it reads as part of it. */
  .chip {
    display: inline-block;
    margin: 0 0.35rem 0.1rem 0;
    padding: 0 0.4rem;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface-2);
    font-size: 0.92rem;
    white-space: nowrap;
  }

  td.num {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .muted,
  tr.off td,
  tr.off .caption,
  tr.off code,
  tr.off .chip {
    color: var(--text-faint);
  }

</style>
