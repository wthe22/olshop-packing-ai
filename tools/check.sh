#!/usr/bin/env bash
# The checks of docs/development/code-rules.md ("The checks"), in that order, stopping at the first
# failure. Run from any folder: the repository root is taken from this script's own path.
#
#   bash tools/check.sh              before each commit: format; clippy and the tests of the crates the
#                                    uncommitted changes touch and of every crate that uses them; the
#                                    size, lint and comment gates; the front end's check and tests when
#                                    it changed (tools/changed-parts.mjs)
#   bash tools/check.sh --full       every crate and the front end, whatever changed
#   bash tools/check.sh --coverage   --full, then the coverage compare: before each build of var/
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

step() { printf '\n== %s\n' "$*"; }

if [ "$FULL" = 1 ]; then
  CRATES=("*")
  FRONT_END=yes
else
  mapfile -t CRATES < <(node tools/changed-parts.mjs crates)
  FRONT_END="$(node tools/changed-parts.mjs front-end)"
fi

step "cargo fmt --all --check"
cargo fmt --all --check

# The parameter limit is a plain deny; the cognitive-complexity warning is counted by
# tools/check-lint.mjs, not by `-D warnings`.
LINTS=(-D warnings -D clippy::too_many_arguments -A clippy::cognitive_complexity)
if [ "${#CRATES[@]}" = 0 ]; then
  step "no crate changed: no clippy, no Rust tests"
else
  if [ "${CRATES[0]}" = "*" ]; then
    PACKAGES=(--workspace)
  else
    PACKAGES=()
    for crate in "${CRATES[@]}"; do PACKAGES+=(-p "$crate"); done
  fi
  step "cargo clippy ${PACKAGES[*]} --all-targets"
  cargo clippy "${PACKAGES[@]}" --all-targets -- "${LINTS[@]}"

  step "cargo test ${PACKAGES[*]}"
  cargo test "${PACKAGES[@]}"
fi

step "node tools/check-size.mjs"
node tools/check-size.mjs

step "node tools/check-lint.mjs"
node tools/check-lint.mjs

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

if [ "$COVERAGE" = 1 ]; then
  step "node tools/check-coverage.mjs"
  node tools/check-coverage.mjs
fi

printf '\nall checks passed\n'
