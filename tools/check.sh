#!/usr/bin/env bash
# The checks of docs/development/code-rules.md ("The checks"). The Rust part, the front end and the
# coverage need nothing of each other and run at the same time; a part stops at its first failure, and
# each part's output is printed when all are done. Run from any folder: the repository root is taken
# from this script's own path.
#
#   bash tools/check.sh              before each commit, and all an alpha needs: format; clippy and the
#                                    tests of the crates the uncommitted changes touch and of every crate
#                                    that uses them; the size, lint and comment gates; the front end's
#                                    check and tests when it changed (tools/changed-parts.mjs)
#   bash tools/check.sh --full       every crate and the front end, whatever changed
#   bash tools/check.sh --coverage   --full with the coverage compare, whose run is the one that runs the
#                                    Rust tests: before a beta, an rc and a release
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

FULL=0
COVERAGE=0
for arg in "$@"; do
  case "$arg" in
    --full) FULL=1 ;;
    --coverage) FULL=1; COVERAGE=1 ;;
    *) echo "usage: tools/check.sh [--full | --coverage]" >&2; exit 2 ;;
  esac
done

if [ "$FULL" = 1 ]; then
  # Without it every PDF test passes over its work and is green.
  if [ ! -f vendor/pdfium.dll ] && ! compgen -G "vendor/libpdfium.*" >/dev/null; then
    echo "error: PDFium is missing in vendor/, so no PDF test would run: bash tools/get-pdfium.sh" >&2
    exit 1
  fi
  CRATES=("*")
  FRONT_END=yes
else
  mapfile -t CRATES < <(node tools/changed-parts.mjs crates)
  FRONT_END="$(node tools/changed-parts.mjs front-end)"
fi

step() { printf '\n== %s\n' "$*"; }

rust() {
  set -e
  step "cargo fmt --all --check"
  cargo fmt --all --check

  # The parameter limit is a plain deny; the cognitive-complexity warning is counted by
  # tools/check-lint.mjs, not by `-D warnings`.
  local lints=(-D warnings -D clippy::too_many_arguments -A clippy::cognitive_complexity)
  if [ "${#CRATES[@]}" = 0 ]; then
    step "no crate changed: no clippy, no Rust tests"
  else
    local packages=()
    if [ "${CRATES[0]}" = "*" ]; then
      packages=(--workspace)
    else
      for crate in "${CRATES[@]}"; do packages+=(-p "$crate"); done
    fi
    step "cargo clippy ${packages[*]} --all-targets"
    cargo clippy "${packages[@]}" --all-targets -- "${lints[@]}"

    if [ "$COVERAGE" = 0 ]; then
      step "cargo test ${packages[*]}"
      cargo test "${packages[@]}"
    fi
  fi

  step "node tools/check-lint.mjs"
  node tools/check-lint.mjs
}

front_end() {
  set -e
  step "node tools/check-size.mjs"
  node tools/check-size.mjs

  step "node tools/check-comments.mjs"
  node tools/check-comments.mjs

  if [ "$FRONT_END" = yes ]; then
    step "cd app && npm run check"
    (cd app && npm run check)

    step "cd app && npm test"
    (cd app && npm test)
  else
    step "the front end did not change: no front-end check or tests"
  fi
}

coverage() {
  set -e
  step "node tools/check-coverage.mjs"
  node tools/check-coverage.mjs
}

PARTS=(rust front_end)
if [ "$COVERAGE" = 1 ]; then
  PARTS+=(coverage)
  # Two Rust builds at once: each takes half the processor.
  export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-$((($(nproc) + 1) / 2))}"
fi

LOGS="$(mktemp -d)"
trap 'rm -rf "$LOGS"' EXIT
PIDS=()
for part in "${PARTS[@]}"; do
  ("$part") >"$LOGS/$part" 2>&1 &
  PIDS+=($!)
done
FAILED=()
for i in "${!PARTS[@]}"; do
  wait "${PIDS[$i]}" || FAILED+=("${PARTS[$i]}")
  cat "$LOGS/${PARTS[$i]}"
done

if [ "${#FAILED[@]}" != 0 ]; then
  printf '\nchecks failed: %s\n' "${FAILED[*]}" >&2
  exit 1
fi
printf '\nall checks passed\n'
