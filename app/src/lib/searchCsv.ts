// Search's **Export** (search.md, *Export*): the rows as a CSV file, one line per item line of an
// order; the order's own columns are on its first line only and blank on the rest.

import type { SearchItem, SearchRow } from "./api/search";

type Cell = string | number | null;

// A column of the order, or of one item line.
type Column = { head: string } & (
  | { order: (row: SearchRow) => Cell }
  | { item: (item: SearchItem) => Cell }
);

const columns: Column[] = [
  { head: "Read Time", order: (row) => `${row.day} ${row.batch_time}` },
  { head: "Batch", order: (row) => row.batch },
  { head: "Input Hash", order: (row) => row.input_hash },
  { head: "Input Page", order: (row) => pages(row.input_first_page, row.input_last_page) },
  { head: "Shop", order: (row) => row.shop },
  { head: "Order ID", order: (row) => row.order_id },
  { head: "Courier", order: (row) => row.courier },
  { head: "Tracking ID", order: (row) => row.tracking_id },
  { head: "Qty", item: (item) => item.quantity },
  { head: "Product Name", item: (item) => item.name },
  { head: "Variant", item: (item) => item.variant },
  { head: "SKU", item: (item) => item.sku },
  { head: "Weight (g)", order: (row) => (row.weight === "not_printed" ? null : row.weight.grams) },
  { head: "Ship By", order: (row) => row.ship_by },
  { head: "Province", order: (row) => row.area.province },
  { head: "City", order: (row) => row.area.city },
  { head: "District", order: (row) => row.area.district },
];

// An order of several label pages: "3..4". Excel reads "3-4" as a date and "3:4" as a time.
function pages(first: number, last: number): string {
  return first === last ? `${first}` : `${first}..${last}`;
}

// A cell as CSV writes it: quoted when it holds a comma, a quote or a line break.
function cell(value: Cell): string {
  const text = value === null ? "" : String(value);
  return /[",\r\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text;
}

function line(cells: Cell[]): string {
  return cells.map(cell).join(",");
}

// One line of `row`: its item line `item` (none for an order without items), with the order's
// columns when `first`.
function rowLine(row: SearchRow, item: SearchItem | null, first: boolean): string {
  return line(
    columns.map((column) => {
      if ("order" in column) return first ? column.order(row) : null;
      return item ? column.item(item) : null;
    }),
  );
}

// The CSV text of `rows` in their order, lines ending in CRLF as Excel writes them.
export function searchCsv(rows: SearchRow[]): string {
  const lines = [line(columns.map((column) => column.head))];
  for (const row of rows) {
    const items: (SearchItem | null)[] = row.items.length > 0 ? row.items : [null];
    items.forEach((item, index) => lines.push(rowLine(row, item, index === 0)));
  }
  return lines.map((text) => `${text}\r\n`).join("");
}
