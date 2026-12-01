// Search's **Export** (search.md, *Export*): the rows as a CSV file, one line per item line of an
// order; the order's own columns are on its first line only and blank on the rest.

import type { SearchItem, SearchRow } from "./api/search";

type Cell = string | number | null;

// The order's columns: its date, where it was saved and printed, the receiver's area and its input.
const orderColumns: [string, (row: SearchRow) => Cell][] = [
  ["Date", (row) => row.day],
  ["Saved", (row) => row.batch_time],
  ["Account", (row) => row.account],
  ["Shop", (row) => row.shop],
  ["Order ID", (row) => row.order_id],
  ["Courier", (row) => row.courier],
  ["Tracking ID", (row) => row.tracking_id],
  ["Batch", (row) => row.batch],
  ["Group", (row) => row.group],
  ["Group name", (row) => row.group_name],
  ["Pages", (row) => pages(row.first_page, row.last_page)],
  ["Province", (row) => row.area.province],
  ["City", (row) => row.area.city],
  ["District", (row) => row.area.district],
  ["Ship by", (row) => row.ship_by],
  ["Weight (g)", (row) => (row.weight === "not_printed" ? null : row.weight.grams)],
  ["Qty Total", (row) => row.total_quantity],
  ["Input file", (row) => row.input],
  ["Input pages", (row) => pages(row.input_first_page, row.input_last_page)],
  ["Reprinted", (row) => row.reprints.length],
];

// One item line's columns.
const itemColumns: [string, (item: SearchItem) => Cell][] = [
  ["Quantity", (item) => item.quantity],
  ["Product name", (item) => item.name],
  ["Variation", (item) => item.variant],
  ["Seller SKU", (item) => item.sku],
];

function pages(first: number, last: number): string {
  return first === last ? `${first}` : `${first}-${last}`;
}

// A cell as CSV writes it: quoted when it holds a comma, a quote or a line break.
function cell(value: Cell): string {
  const text = value === null ? "" : String(value);
  return /[",\r\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text;
}

function line(cells: Cell[]): string {
  return cells.map(cell).join(",");
}

// The CSV text of `rows` in their order, lines ending in CRLF as Excel writes them.
export function searchCsv(rows: SearchRow[]): string {
  const lines = [line([...orderColumns, ...itemColumns].map(([head]) => head))];
  for (const row of rows) {
    const blank = orderColumns.map(() => null);
    const items: (SearchItem | null)[] = row.items.length > 0 ? row.items : [null];
    items.forEach((item, index) => {
      const order = index === 0 ? orderColumns.map(([, value]) => value(row)) : blank;
      const lineCells = item ? itemColumns.map(([, value]) => value(item)) : itemColumns.map(() => null);
      lines.push(line([...order, ...lineCells]));
    });
  }
  return lines.map((text) => `${text}\r\n`).join("");
}
