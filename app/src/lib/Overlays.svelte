<script lang="ts">
  // The screens that open over the current one: Search, Stats, Reminders, Shops, Sort rules, Parse rules, Settings, Archive, Reprint, and
  // Check data and the changelog (whose Close returns to Settings), in the shared
  // frame with their titles, each as wide as its content needs and centred on a big window. An open
  // draft is kept; whether it shows is the shell's own state.
  import type { Shell } from "./shell.svelte";
  import Overlay from "./Overlay.svelte";
  import ReprintScreen from "./ReprintScreen.svelte";
  import SearchScreen from "./SearchScreen.svelte";
  import RangeSummaryScreen from "./RangeSummaryScreen.svelte";
  import RemindersScreen from "./RemindersScreen.svelte";
  import SortRulesScreen from "./SortRulesScreen.svelte";
  import ParseRulesScreen from "./ParseRulesScreen.svelte";
  import SettingsScreen from "./SettingsScreen.svelte";
  import ShopsScreen from "./ShopsScreen.svelte";
  import ArchiveScreen from "./ArchiveScreen.svelte";
  import ChangelogScreen from "./ChangelogScreen.svelte";
  import CheckDataScreen from "./CheckDataScreen.svelte";
  import { mayClose } from "./leaving";
  import { texts } from "../texts";

  let { shell }: { shell: Shell } = $props();

  // A screen with a form asks first while its changes are not saved.
  const close = async () => {
    if (await mayClose()) shell.closeOverlay();
  };
</script>

{#if shell.overlay === "search"}
  <Overlay title={texts.search.title} width="var(--panel-wide)" onClose={shell.closeOverlay}>
    <SearchScreen
      day={shell.day}
      today={shell.today}
      onOpenOutput={shell.outputs.view}
    />
  </Overlay>
{:else if shell.overlay === "summary"}
  <Overlay title={texts.range.title} width="var(--panel-wide)" onClose={shell.closeOverlay}>
    <RangeSummaryScreen
      today={shell.today}
      writing={shell.writing}
      readsLabels={shell.batch.readsLabels}
      waitFor={shell.waitFor}
      onOpenDate={shell.openDate}
    />
  </Overlay>
{:else if shell.overlay === "reminders"}
  <Overlay title={texts.reminders.title} width="var(--panel-wide)" onClose={shell.closeOverlay}>
    <RemindersScreen {shell} />
  </Overlay>
{:else if shell.overlay === "shops"}
  <Overlay title={texts.shopsPage.title} width="52rem" onClose={close}>
    <ShopsScreen onSaved={() => void Promise.all([shell.batch.refreshPlan(), shell.refreshOverview()])} />
  </Overlay>
{:else if shell.overlay === "sort-rules"}
  <!-- As wide as a group's widest boxes, so on a wide screen its buttons stay by them. -->
  <Overlay title={texts.sortRules.title} width="67rem" onClose={close}>
    <SortRulesScreen
      draftBatch={shell.batch.open ? (shell.batch.read?.amend ?? shell.nextBatch) : null}
      onClose={shell.closeOverlay}
      onSaved={shell.batch.refreshPlan}
    />
  </Overlay>
{:else if shell.overlay === "parse-rules"}
  <!-- As wide as the list beside a form at its widest, so on a wide screen a form's buttons stay by it. -->
  <Overlay title={texts.parseRules.title} width="88rem" onClose={close}>
    <ParseRulesScreen />
  </Overlay>
{:else if shell.overlay === "settings"}
  <Overlay title={texts.settings.title} width="var(--panel-narrow)" onClose={shell.closeOverlay}>
    <SettingsScreen
      about={shell.about}
      dataFolder={shell.dataFolder}
      theme={shell.theme}
      onTheme={shell.chooseTheme}
      onChangeFolder={shell.changeFolder}
      onOpenFolder={() => shell.dataFolder && shell.openFolder(shell.dataFolder)}
      onChangelog={() => shell.navigate("changelog")}
      onCheckData={() => shell.navigate("check-data")}
      archiving={shell.archiving}
    />
  </Overlay>
{:else if shell.overlay === "archive"}
  <Overlay title={texts.archive.title} width="var(--panel-narrow)" onClose={shell.closeOverlay}>
    <ArchiveScreen archiving={shell.archiving} today={shell.today} />
  </Overlay>
{:else if shell.overlay === "changelog" && shell.about}
  <Overlay title={texts.settings.changelog} width="var(--panel-text)" onClose={() => shell.navigate("settings")}>
    <ChangelogScreen version={shell.about.version} />
  </Overlay>
{:else if shell.overlay === "check-data"}
  <Overlay
    title={texts.check.title}
    width="var(--panel-narrow)"
    noted={shell.unfinished.tampered === null}
    onClose={() => shell.navigate("settings")}
  >
    <CheckDataScreen {shell} />
  </Overlay>
{:else if shell.overlay === "reprint"}
  <ReprintScreen {shell} />
{/if}
