// The output (or, from Search, the stored input) the app's own viewer shows (`PdfViewer`): its bytes as an address the web view's PDF
// viewer opens, at a page of it, and the width of its first page, which sizes the viewer. The address
// is let go when the viewer closes or shows another.

export interface ShownPdf {
  day: string;
  // The file in the date folder, which **Open with default app** opens.
  file: string;
  // What the title names: the file, or for a stored input the name it was read under.
  name: string;
  // What the viewer's frame loads: the bytes' address and the page it opens at, `#page=3`.
  src: string;
  // The first page's width in PDF points, as it is shown (turned a quarter: its height).
  pageWidth: number;
}

// A page whose size cannot be read is taken as A4, the summary PDF's.
const A4_WIDTH = 595;

// The first page's width in points, from its `/MediaBox` (PDFium writes the outputs' page
// dictionaries as plain text), turned by its `/Rotate`.
export function pageWidth(bytes: ArrayBuffer): number {
  const text = new TextDecoder("latin1").decode(bytes);
  const box = /\/MediaBox\s*\[\s*([-\d.]+)\s+([-\d.]+)\s+([-\d.]+)\s+([-\d.]+)\s*\]/.exec(text);
  if (!box) return A4_WIDTH;
  const [left, bottom, right, top] = box.slice(1).map(Number);
  const turned = /\/Rotate\s+(90|270)\b/.test(text);
  const width = Math.abs(turned ? top - bottom : right - left);
  return width > 0 ? width : A4_WIDTH;
}

export class PdfView {
  shown = $state<ShownPdf | null>(null);

  // The bytes' address without the page, to let go of.
  private address: string | null = null;

  // Show `file` of `day` from its bytes, at `page` (counted from 1), titled `name`.
  show(day: string, file: string, bytes: ArrayBuffer, page: number, name = file) {
    this.close();
    this.address = URL.createObjectURL(new Blob([bytes], { type: "application/pdf" }));
    this.shown = { day, file, name, src: `${this.address}#page=${page}`, pageWidth: pageWidth(bytes) };
  }

  close = () => {
    if (this.address) URL.revokeObjectURL(this.address);
    this.address = null;
    this.shown = null;
  };
}
