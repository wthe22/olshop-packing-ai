<script lang="ts" module>
  // The line icons of the title bar, the panel, the dialogs, Settings and Sort rules (24 × 24, drawn with the text colour).
  const paths = {
    panel: "M3 5h18v14H3zM9 5v14",
    search: "M10.5 4a6.5 6.5 0 1 1 0 13 6.5 6.5 0 0 1 0-13zM15.5 15.5 21 21",
    summary: "M4 20h16M7 16v-5M12 16V5M17 16v-8",
    shops: "M5 4h14l2 5a3 3 0 0 1-6 0 3 3 0 0 1-6 0 3 3 0 0 1-6 0zM5 12v8h14v-8M10 20v-5h4v5",
    rules: "M4 6h16M4 12h10M4 18h6",
    parse: "M4 8V4h4M16 4h4v4M20 16v4h-4M8 20H4v-4M8 10h8M8 14h5",
    settings:
      "M12 9a3 3 0 1 1 0 6 3 3 0 0 1 0-6zM10.4 5.2L10.5 2.3L13.5 2.3L13.6 5.2L15.7 6L17.8 4.1L19.9 6.2L18 8.3L18.8 10.4L21.7 10.5L21.7 13.5L18.8 13.6L18 15.7L19.9 17.8L17.8 19.9L15.7 18L13.6 18.8L13.5 21.7L10.5 21.7L10.4 18.8L8.3 18L6.2 19.9L4.1 17.8L6 15.7L5.2 13.6L2.3 13.5L2.3 10.5L5.2 10.4L6 8.3L4.1 6.2L6.2 4.1L8.3 6z",
    light:
      "M12 8a4 4 0 1 1 0 8 4 4 0 0 1 0-8zM12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4",
    dark: "M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z",
    system: "M3 4h18v12H3zM8 20h8M12 16v4",
    plus: "M12 5v14M5 12h14",
    close: "M6 6l12 12M18 6 6 18",
    check: "M5 12.5l4.5 4.5L19 7",
    folder: "M3 6h6l2 2h10v11H3z",
    file: "M6 3h8l4 4v14H6zM14 3v4h4",
    chevron: "M9 6l6 6-6 6",
    up: "M12 19V5M6 11l6-6 6 6",
    down: "M12 5v14M6 13l6 6 6-6",
    trash: "M4 7h16M10 7V4h4v3M6 7l1 13h10l1-13M10 11v6M14 11v6",
    archive: "M3 4h18v4H3zM5 8v12h14V8M10 12h4",
    bell: "M6 16v-5a6 6 0 0 1 12 0v5l2 2H4zM10 21h4",
    warning: "M12 3 2 20h20zM12 10v4M12 17v.5",
    // Its lines lie on whole pixels at size 15, so they stay thin.
    clock: "M12 2.4a9.6 9.6 0 1 1 0 19.2 9.6 9.6 0 0 1 0-19.2zM12 6.4V12h4",
    more: "M5 11.2a.8.8 0 1 1 0 1.6.8.8 0 0 1 0-1.6zM12 11.2a.8.8 0 1 1 0 1.6.8.8 0 0 1 0-1.6zM19 11.2a.8.8 0 1 1 0 1.6.8.8 0 0 1 0-1.6z",
  } as const;

  export type IconName = keyof typeof paths;
</script>

<script lang="ts">
  let { name, size = 18 }: { name: IconName; size?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.8"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"><path d={paths[name]} /></svg
>

<style>
  svg {
    flex: none;
    vertical-align: middle;
  }
</style>
