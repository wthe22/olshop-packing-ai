<script lang="ts">
  // The save in flight: the stage and a progress bar
  // while *Save batch* runs, and the findings dialog the check before saving ends with. The dialog's
  // *Save anyway* is handed back to the screen, which runs the save again. Nothing is written here.
  import type { SaveProgress } from "./api/batch";
  import { saveStageText, texts } from "../texts";
  import type { Findings } from "./saveCheck";
  import SaveCheckDialog from "./SaveCheckDialog.svelte";
  import WorkingDialog from "./WorkingDialog.svelte";

  let {
    saving,
    progress,
    findings,
    line,
    cancel,
    onSaveAnyway,
    onCancel,
    onReadOnly,
  }: {
    saving: boolean;
    // The last `save-progress` event; `null` before the first one arrives.
    progress: SaveProgress | null;
    // What the check before saving caught; `null` while there is nothing to show.
    findings: Findings | null;
    line?: string;
    cancel?: string;
    onSaveAnyway: (() => void) | null;
    onCancel: () => void;
    onReadOnly?: () => void;
  } = $props();

  // The save's stage and progress line: the event's stage in plain words, or *Saving* before
  // the first `save-progress` arrives.
  const savingText = $derived(
    progress ? saveStageText(progress.stage, progress.page, progress.pages) : texts.plan.saving,
  );
  // A stage of one step has no part to show: its bar moves, never stands empty.
  const measured = $derived(progress !== null && progress.pages > 1);
</script>

{#if saving}
  <WorkingDialog text={savingText} done={progress?.page} all={measured ? progress?.pages : undefined} />
{/if}

{#if findings}
  <SaveCheckDialog {findings} busy={saving} {line} {cancel} {onSaveAnyway} {onCancel} {onReadOnly} />
{/if}
