<script lang="ts">
  // A name on one line, cut in the middle when it has no room: its start gives way with …, its last
  // word always shows. The whole name stands on hover.
  let {
    name,
    end = 16,
    title = name,
  }: {
    name: string;
    // How many letters of its last word always show, at most.
    end?: number;
    // `null` where the part around it says it.
    title?: string | null;
  } = $props();

  const at = $derived(Math.max(0, name.lastIndexOf(" ") + 1, name.length - end));
</script>

<span class="cut" {title}
  >{#if at > 0}<span class="start">{name.slice(0, at)}</span>{/if}<span class="end">{name.slice(at)}</span></span
>

<style>
  .cut {
    display: flex;
    min-width: 0;
  }

  .start {
    min-width: var(--cut-start, 0);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: pre;
  }

  .end {
    flex: none;
    white-space: pre;
  }
</style>
