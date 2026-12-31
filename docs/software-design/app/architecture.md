# Architecture

## Diagram

```
┌───────────────────────── PC app (Packing.exe + pdfium.dll) ─────────────────────────┐
│  Window: Svelte + TypeScript (the screens of ui/)                                   │
│        │  invoke("read_labels", …) / events ("read-progress", "save-progress")      │
│        ▼                                                                            │
│  packing-app (Tauri 2): commands, the open draft, the worker thread                  │
│        ▼                                                                            │
│  packing-batch  the batch steps: read a draft, save, revert, amend, Printed, migrate│
│        ├──► packing-engine  rules, filters, pages → copies → orders, repeats, plan,  │
│        │                    order contents, a batch's facts. No PDF, no file         │
│        ├──► packing-pdf     PDFium: page text and images, copy pages, summary PDF   │
│        ├──► packing-store   lock, the date's files, inputs and outputs, index        │
│        └──► packing-verify  lopdf: page digests and the checks of a batch           │
└─────────────────────────────────────────────────────────────────────────────────────┘
packing-cli (developer tool): the same crates from the command line, for tests and sample runs
```

## Who may use whom

What checks an output is never the code that made it: `packing-verify` shares no code and no PDF library
with the crates that read and write ([verification](verification.md)).

| Crate | Uses | Never uses |
|---|---|---|
| `packing-engine` | `regex`, `jiff`, `serde`, `toml` | PDFium, files, the other crates |
| `packing-pdf` | `packing-engine` (its types), `pdfium-render` | `packing-store`, `packing-verify` |
| `packing-store` | `packing-engine` (its types), `toml`, `jiff`, `sha2`, `xxhash-rust` | PDFium, `packing-pdf`, `packing-verify` |
| `packing-verify` | `lopdf`, `regex`, `serde`, `toml`, `sha2`, `xxhash-rust` | `packing-engine`, `packing-pdf`, `packing-store`, PDFium |
| `packing-batch` | `packing-engine`, `packing-pdf`, `packing-store`, `packing-verify` | — |
| `packing-app`, `packing-cli` | all of the above | — |

`packing-verify` reads the date's files into types of its own, so a field the writer gets wrong
is read as written, not as meant.

## Stack

| Need | Choice | Note |
|---|---|---|
| Language | Rust (stable, edition 2024) | One language for every crate and the window's back end |
| Window | Tauri 2 | Uses the Edge WebView2 that comes with Windows 11 |
| Screens | Svelte 5 + SvelteKit (static adapter) + TypeScript + Vite | Plain CSS, no component library |
| Read, copy, write PDFs | `pdfium-render` 0.9.4 + `pdfium.dll` (bblanchon/pdfium-binaries, `chromium/7881`) | Text with positions, image bytes, page copy, a summary PDF saved on request ([D-APP-1](../decisions/app.md)) |
| Verify PDFs | `lopdf` | The verifier's only PDF library: page objects, content streams, the summary's text |
| TOML | `toml` (read) + `toml_edit` (write back keeping comments) | `packing-app.toml`, `parser.toml`, `config.toml`, `app.toml`, `day.toml`, `problems.toml`, `summary.toml`, `checksum.toml` |
| Dates | `jiff` | Dates of the labels, `*_time` |
| Hashes | `xxhash-rust` (XXH3-64), `sha2` (SHA-256) | XXH3-64: logo and shape hashes, page fingerprints and digests. SHA-256: input files and the date's files; an input's name ends in its first 12 characters |
| Tests | `cargo test`; `svelte-check` and vitest for the screens | Fixtures written by the Rust fixture writer ([testing](../../development/testing.md)) |
| Build | `tools/make-portable.sh` | No installer; the program folder ([program](program.md#program-folder)) |

## Threads

PDFium is not thread-safe: all PDFium work runs on one worker thread that owns the library, and the
batch steps send it jobs; a job opens the files it needs and closes them before it returns. The open
draft (its copies, orders and plan) is the app's until it is saved or cancelled. The verifier, the
dates' summaries and a search run on their own threads; the Cleanup page looks at up to four dates at once; a date's files are written only by the command that holds the draft,
one commit at a time.

## Text runs from PDFium

The slip rules work on *runs* (a piece of text with its x, y). PDFium gives characters and text objects,
so `packing-pdf` rebuilds the runs:

- **One character per text object** (the downloaded labels, made by wkhtmltopdf, and the test fixtures):
  drop the space and line-break characters PDFium adds (their boxes are empty), sort by line then x, start
  a new run on a new line, a change of font name, or a gap over 5 pt; put a space for a gap over 1 pt. The
  font name matters: `Qty Total:` (bold) and its value are as close as two words.
- **Several characters per text object** (the Shopee-style label's edge texts make its page one of
  these): one run per text object, characters in their order; two objects on one line whose gap is not a
  space (the next starts left of, or within 1 pt of, the previous one's right edge) are one run, so a word
  the label splits at a font change (`V` + `ariasi`) is read whole.
- **Hyphen at a line end**: PDFium reports it as U+0002; it is read as `-`, so the wrap rule (no space
  after a trailing `-`) applies.
