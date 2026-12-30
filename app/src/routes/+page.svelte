<script lang="ts">
  // The app shell's view: the state and the Tauri commands live in
  // `shell.svelte.ts` and the overlay dialogs in `Overlays.svelte`; here it only picks the screen
  // and wires the pieces. The way from **New batch** or **Amend** to the saved batch is `preparedBatch.svelte.ts`.
  import { onMount, untrack } from "svelte";
  import { startTexts } from "../startTexts";
  import { texts } from "../texts";
  import { Shell } from "../lib/shell.svelte";
  import Frame from "../lib/Frame.svelte";
  import Panel from "../lib/Panel.svelte";
  import StartPrompt from "../lib/StartPrompt.svelte";
  import ReadOnlyPrompt from "../lib/ReadOnlyPrompt.svelte";
  import MigrationPrompt from "../lib/MigrationPrompt.svelte";
  import UnfinishedNote from "../lib/UnfinishedNote.svelte";
  import UnfinishedPrompt from "../lib/UnfinishedPrompt.svelte";
  import DayScreen from "../lib/DayScreen.svelte";
  import SummaryScreen from "../lib/SummaryScreen.svelte";
  import NewBatchScreen from "../lib/NewBatchScreen.svelte";
  import PlanScreen from "../lib/PlanScreen.svelte";
  import SaveProgress from "../lib/SaveProgress.svelte";
  import Overlays from "../lib/Overlays.svelte";
  import PdfViewer from "../lib/PdfViewer.svelte";
  import { viewInput } from "../lib/inputView";
  import ConfirmDialog from "../lib/ConfirmDialog.svelte";
  import ErrorBar from "../lib/ErrorBar.svelte";
  import WorkingDialog from "../lib/WorkingDialog.svelte";
  import { applyTheme } from "../lib/theme";
  import { followChanges } from "../lib/changes";
  import { askBeforeClosing } from "../lib/closing";
  import { followToday } from "../lib/today";

  // Below the smallest window width the panel hides on its own.
  const SMALLEST_WIDTH = 1024;

  const shell = new Shell();
  $effect(() => applyTheme(shell.theme));
  // An error may have left an operation unfinished: it is asked about at once. Only a new error looks
  // again, not what the look reads and sets.
  $effect(() => {
    if (shell.error !== null) untrack(() => void shell.unfinished.look());
  });
  // The screens whose forms can hold changes not saved.
  const FORMS = ["shops", "sort-rules", "parse-rules"];
  const mayLose = $derived(shell.batch.preparing || FORMS.includes(shell.overlay ?? ""));
  $effect(() => {
    if (mayLose) return askBeforeClosing(() => shell.batch.preparing);
  });
  onMount(() => {
    shell.load();
    const onKey = (event: KeyboardEvent) => {
      if (event.ctrlKey && event.key.toLowerCase() === "b") {
        event.preventDefault();
        shell.togglePanel();
      }
    };
    const onResize = () => {
      if (window.innerWidth < SMALLEST_WIDTH) shell.panelShown = false;
    };
    onResize();
    window.addEventListener("keydown", onKey);
    window.addEventListener("resize", onResize);
    // Another copy of the app may write to the same data folder; a folder added in Explorer too.
    const stopFollowing = followChanges(shell);
    const stopToday = followToday(shell);
    return () => {
      stopFollowing();
      stopToday();
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("resize", onResize);
    };
  });
</script>

{#if !shell.ready}
  <p class="boot">{texts.day.loading}</p>
{:else if shell.needsFolder}
  <StartPrompt
    exeDir={shell.exeDir}
    version={shell.version}
    busy={shell.busy}
    onUse={shell.useProgramFolder}
    onChoose={shell.chooseFolder}
  />
{:else if shell.openProblem === null && shell.unfinished.current !== null && shell.unfinished.asking}
  <UnfinishedPrompt
    version={shell.version}
    change={shell.unfinished.current}
    busy={shell.unfinished.busy || shell.busy}
    error={shell.error}
    onResume={() => shell.unfinished.resume()}
    onDiscard={shell.unfinished.discard}
    onReadOnly={shell.openReadOnly}
  />
{:else if shell.openProblem === null && shell.migration !== null}
  <MigrationPrompt
    version={shell.version}
    migration={shell.migration}
    busy={shell.busy}
    progress={shell.migrationProgress}
    attempted={shell.migrationLeft}
    error={shell.error}
    onMigrate={shell.migrate}
    onReadOnly={shell.openReadOnly}
  />
{:else if shell.openProblem !== null}
  <ReadOnlyPrompt
    version={shell.version}
    problem={shell.openProblem}
    busy={shell.busy}
    error={shell.error}
    onOpen={shell.openReadOnly}
  />
{:else}
  <div class="window">
    <UnfinishedNote />
    <Frame
      overlay={shell.overlay}
      version={shell.version}
      onTogglePanel={shell.togglePanel}
      onNavigate={shell.navigate}
    />
    <div class="body">
      {#if shell.panelShown && shell.panel}
        <Panel
          panel={shell.panel}
          day={shell.day}
          today={shell.today}
          folds={shell.panelList.folds}
          onToggleMonth={shell.panelList.toggle}
          onOpenDate={shell.openDate}
          onOpenFolder={shell.openFolder}
          onOpenArchive={() => shell.navigate("archive")}
        />
      {/if}
      <div class="screen">
        {#if shell.screen === "day"}
          <DayScreen
            day={shell.day}
            today={shell.today}
            overview={shell.overview}
            failed={shell.error !== null}
            dataFolder={shell.dataFolder}
            saved={shell.savedMessage}
            amending={shell.batch.amending}
            reading={shell.batch.amendReading}
            onOpenOutput={(file, page) => shell.outputs.view(shell.day, file, page)}
            onPrint={(file, mark) => shell.outputs.print(shell.day, file, mark)}
            onOpenFolder={shell.openFolder}
            onUnsend={shell.outputs.unsend}
            onSetPrinted={shell.outputs.setPrinted}
            onNewBatch={shell.batch.start}
            onSummary={shell.openSummary}
            onReprint={() => shell.navigate("reprint")}
            onAmend={shell.batch.amend}
            onRevert={shell.outputs.revert}
            onFiles={shell.dateFiles.answer}
          />
        {:else if shell.screen === "summary" && shell.overview}
          <SummaryScreen
            day={shell.day}
            today={shell.today}
            overview={shell.overview}
            batch={shell.summaryBatch}
            writing={shell.writing}
            onSave={shell.saveSummary}
            onBack={() => (shell.screen = "day")}
          />
        {:else if shell.screen === "new-batch"}
          <NewBatchScreen
            day={shell.day}
            today={shell.today}
            batchNumber={shell.nextBatch}
            amend={shell.batch.redo}
            files={shell.batch.files}
            onFiles={(next) => (shell.batch.files = next)}
            bind:checkBefore={shell.batch.checkBefore}
            lastRead={shell.batch.read}
            draftOpen={shell.batch.open}
            onPlan={shell.batch.onPlan}
            onResult={shell.batch.onPicked}
            onContinue={shell.batch.toPlan}
            onCancel={shell.batch.cancel}
            onView={(file, page) => viewInput(shell, file, page)}
          />
        {:else if shell.screen === "plan" && shell.batch.read}
          {#key shell.batch.planVersion}
            <PlanScreen
              day={shell.day}
              today={shell.today}
              batchNumber={shell.nextBatch}
              read={shell.batch.read}
              onSaved={shell.batch.onSaved}
              onFailed={shell.unfinished.look}
              onBack={shell.batch.back}
              onEditRule={() => shell.navigate("sort-rules")}
              onCancel={shell.batch.cancel}
            />
          {/key}
        {/if}
      </div>
    </div>
  </div>

  <Overlays {shell} />
  <PdfViewer viewer={shell.viewer} />
  <WorkingDialog text={shell.working} />
  <ErrorBar error={shell.error} onClose={() => (shell.error = null)} />
{/if}

<!-- A resumed operation, over the screen of its date. -->
<SaveProgress
  saving={shell.unfinished.resuming}
  progress={shell.unfinished.progress}
  findings={shell.unfinished.findings}
  line={startTexts.unfinished.findings(shell.unfinished.mayKeep)}
  cancel={startTexts.unfinished.discard}
  onSaveAnyway={shell.unfinished.mayKeep ? () => shell.unfinished.resume(true) : null}
  onCancel={shell.unfinished.discard}
  onReadOnly={shell.openReadOnly}
/>

<ConfirmDialog />

<style>
  .window {
    display: flex;
    flex-direction: column;
    height: 100vh;
  }

  .body {
    flex: 1;
    min-height: 0;
    display: flex;
  }

  /* Room for the scroll bar is kept on both sides whether or not it shows, so the column stands in the
     middle and never moves sideways. */
  .screen {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    scrollbar-gutter: stable both-edges;
  }

  /* On a big window the day's screens stand in a column of their own width, centred, all with the same
     edges, so going from the day to a new batch, the plan and the summary moves nothing sideways. */
  .screen > :global(main) {
    max-width: var(--page-width);
    margin-inline: auto;
    padding-inline: 0.5rem;
  }

  .boot {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 60vh;
    color: var(--text-muted);
  }
</style>
