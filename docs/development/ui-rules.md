# UI rules

How to build a screen, a dialog or a text of the PC app. Read it before a task that changes what the owner
sees, and go through the [checklist](#checklist) before the commit. What the screens are, their look and
how a question or a button is worded is the design: [software-design/ui/](../software-design/ui/README.md).

**What a screen is judged by:** whether it looks like the rest of the app, and what it costs the owner in
reading, presses and waiting. The owner is not a developer.

## Before building

- Open the screens most like the one being built (Settings, Plan and Day are the models) and do what they
  do: the same part, in the same place, with the same word. Never a second way to do what another screen
  already does.
- Read the screen's design page and build every rule in it.
- A layout oddity found on the screen being changed is fixed in the same change.

## The shared parts

In `app/src/lib/`. A part that almost fits is changed for every screen, never copied into one.

| For | Use |
|---|---|
| A screen that opens over the current one (Search, Accounts, Settings) | `Overlay` |
| A dialog with the caller's content | `Dialog` |
| A question before an action that deletes or redoes | `confirm.svelte.ts` (`ask`, `choose`), drawn by `ConfirmDialog` |
| A file the owner waits for | `WorkingDialog` |
| A long run's line and bar | `ProgressLine` |
| A count in a card's row, numbers under each other | `Count` |
| A column head that sorts its table | `SortHead` |
| A line icon | `Icon` |
| A menu that closes on Esc or a press outside | `dismiss.ts` |
| Months of dates folded and unfolded | `folds.svelte.ts` |
| A choice of a few fixed values (Light / Dark / System) | the `segmented` radio group, as in `SettingsScreen` |
| Content | a card: rounded, a shaded head, a thin rule between rows, as Settings' sections |
| Colours, sizes, radii | the tokens of `app.css`, never a value written in a component |

## Words

- Every text the owner reads is in a texts module of `app/src/` (`texts.ts`, or its area's module such as
  `searchTexts.ts`); no screen text is written in a component. A new area's texts get their own module,
  joined in `texts.ts`.
- A button is one short word or two for what it does (*Add*, *Save*, *Discard*, *Delete*, *Reprint*). It
  never names its target: not *Add to Wed, 7 Oct*, not *Delete account*, not *Reprint 3 orders*. The
  question's title names the thing; its one line says plainly what will happen and any side effect.
  Where a short word could be read two ways beside another button, the button may say how in a few words:
  *Open with default app* in the PDF viewer, beside the app's own *Open* (D-UI-26, the owner's words).
- **Input PDF and output PDF.** The PDFs the owner downloads and the app reads are *input PDFs*; the group
  PDFs and reprints the app writes are *output PDFs*. Never *label PDF*, in the app, the docs or the code's
  texts.
- **No trailing dots** on the app's own words: a button, a menu item, an option, a prompt, a state, a
  progress line (`Read file`, not `Read file…`). Progress reads `Reading labels: page 3 of 10`, `Writing
  file 2 of 3`. Data too long for its place (a file name, a product name) may be cut short with `…`, its
  whole text on hover: the dots say the text goes on.
- **Plain, in few words.** The main thing first, as simple as it can be without losing what matters or
  becoming unclear; nothing that is not needed. A change is named by what it gives the owner (*Added the shop
  names of each input PDF*), not by how it is stored. A warning stays general (*older versions of Packing may
  not be able to open or change them*); exact versions, file names and rules go behind **Details**, closed at
  first and short too.
- **No walls of text.** A question or progress card says what will happen and how much in one or two lines,
  never a table or list of every item it touches. Progress is one line and a bar.
- Daily screens (Day, the panel) show only what daily work needs. Upkeep (sizes, storage, cleanup) has a
  page of its own.
- No technical words: no table name, file format, hash or engine text in front of the owner unless the
  design asks for it.

## Sizes and looks

- The owner's screens: 1920 × 1080 at 125 % (about 1536 × 800 CSS px) and 1366 × 768 at 125 % (about
  1093 × 580), where layouts break first. Both themes, light and dark.
- Keep actions in view (a sticky foot on a long screen), cap the reading width of a long input, show a
  state plainly (*On* / *Off*, *Unsaved changes*), grey out what cannot be done with the reason as its
  tooltip.
- Look at it in the built program before the commit: tests do not see a layout. The program can be driven
  through the WebView2 DevTools as `tools/guide-pictures.mjs` does (a fresh copy in a temp folder,
  `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<port>`, then `Runtime.evaluate`), with
  `Emulation.setDeviceMetricsOverride` at `deviceScaleFactor: 1.25` for the owner's screens and
  `document.documentElement.dataset.theme` for the theme. A driven **Open** or **Day summary** opens the
  real PDF viewer; leave those clicks to the tests.

## A slow PC, for years

The app runs for years on a 2nd-generation i3, about 3 to 4 times slower than the development PC at
drawing the window.

- No flow freezes the window. Work that can take seconds runs off the window's thread (a Tauri command
  without `async` runs on the main thread) and shows a progress line and **Cancel**.
- A long list is drawn in steps (Search draws 100 cards at a time).
- Memory does not grow with the data folder: no index of every date's orders. Work across dates walks the
  dates from disk, a page at a time; a total not known until the end is fine.
- Measure with a year of made-up dates, not only the test data, and time the window with DevTools CPU
  throttling at 4× as a stand-in for the i3.

## Formatting

The front end has no formatter: code is wrapped by hand at about 120 columns. Never run prettier over a
file (it rewraps whole files to 80 columns). The guards are `npm run check` and `npm test`.

## Checklist

- [ ] Matched Settings, Plan and Day; used the shared parts; no value written outside `app.css`'s tokens.
- [ ] Every text in a texts module; buttons one short word or two; no trailing dots; no wall of text.
- [ ] Looked at in the built program at 1536 × 800 and 1093 × 580, light and dark.
- [ ] Nothing that can take seconds holds the window; long work shows progress and **Cancel**.
