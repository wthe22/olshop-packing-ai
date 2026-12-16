// The rows `RuleRows.svelte` edits, and the rules they are made from and sent back as: an ID rule's
// pattern and a ship-by rule's format are each a row's value.

import type { IdRule, ShipByRule } from "./api/parseRules";

export interface Row {
  origin: number | null;
  caption: string;
  // The pattern or the date format.
  value: string;
  description: string;
}

export const idRows = (rules: IdRule[]): Row[] =>
  rules.map(({ origin, caption, pattern, description }) => ({ origin, caption, value: pattern, description }));

export const shipByRows = (rules: ShipByRule[]): Row[] =>
  rules.map(({ origin, caption, format, description }) => ({ origin, caption, value: format, description }));

// The rows as rules, each box trimmed; a row left empty is left out.
export const idRules = (rows: Row[]): IdRule[] =>
  filled(rows).map(({ origin, caption, value, description }) => ({ origin, caption, pattern: value, description }));

export const shipByRules = (rows: Row[]): ShipByRule[] =>
  filled(rows).map(({ origin, caption, value, description }) => ({ origin, caption, format: value, description }));

const filled = (rows: Row[]): Row[] =>
  rows
    .map((row) => ({
      origin: row.origin,
      caption: row.caption.trim(),
      value: row.value.trim(),
      description: row.description.trim(),
    }))
    .filter((row) => row.caption !== "" || row.value !== "" || row.description !== "");
