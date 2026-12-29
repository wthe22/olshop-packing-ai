# Packing Checker — PC app

A Windows program (Rust + Tauri) for the shop's daily packing work (TikTok Shop / Tokopedia orders):
input PDFs with shipping labels and packing slips → one output PDF per label group (pages unchanged) and an A4 summary.

- **PC app** (repository root): `crates/` (engine, PDF, developer CLI), `app/` (Tauri window with Svelte
  screens), `tools/` (PDFium download, portable build, the gates).

Documentation: [`docs/`](docs/README.md). Status and next step: [`docs/development/plan/`](docs/development/plan/README.md).
Start with [`docs/development/`](docs/development/README.md).

`samples/`, `work/` and `tmp/` contain real order data: confidential, git-ignored, never committed.
