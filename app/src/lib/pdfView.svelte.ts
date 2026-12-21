// What the app's own viewer shows (`PdfViewer`): a PDF's bytes as an address the web view's PDF viewer
// opens, at a page of it, under a title, with the width of its first page, which sizes the viewer, and
// its own **Open with default app**. The Day and Search screens show an output, New batch an input PDF.
// The address is let go when the viewer closes or shows another.

export interface ShownPdf {
  title: string;
  // What the viewer's frame loads: the bytes' address and the page it opens at, `#page=3`.
  src: string;
  // The first page's width in PDF points, as it is shown (turned a quarter: its height).
  pageWidth: number;
  // **Open with default app**: the same file in the PC's PDF viewer.
  openOutside: () => void;
}

// A page whose size cannot be read is taken as A4, the summary PDF's.
const A4_WIDTH = 595;

const latin1 = (bytes: Uint8Array) => new TextDecoder("latin1").decode(bytes);

// The width of the first `/MediaBox` in `text`, turned by a `/Rotate`; `null` when there is none.
function boxWidth(text: string): number | null {
  const box = /\/MediaBox\s*\[\s*([-\d.]+)\s+([-\d.]+)\s+([-\d.]+)\s+([-\d.]+)\s*\]/.exec(text);
  if (!box) return null;
  const [left, bottom, right, top] = box.slice(1).map(Number);
  const turned = /\/Rotate\s+(90|270)\b/.test(text);
  const width = Math.abs(turned ? top - bottom : right - left);
  return width > 0 ? width : null;
}

// A deflated stream's text. What comes out before a fault (bytes after the data's end) is kept: the
// box sought is in it.
async function inflated(data: Uint8Array<ArrayBuffer>): Promise<string> {
  const reader = new Blob([data]).stream().pipeThrough(new DecompressionStream("deflate")).getReader();
  const parts: Uint8Array<ArrayBuffer>[] = [];
  try {
    for (let part = await reader.read(); !part.done; part = await reader.read()) parts.push(part.value);
  } catch {
    // The parts read so far are what the stream holds.
  }
  return latin1(new Uint8Array(await new Blob(parts).arrayBuffer()));
}

// The page dictionaries packed into object streams, as many input PDFs keep them: the first box found.
async function packedWidth(bytes: Uint8Array<ArrayBuffer>, text: string): Promise<number | null> {
  const packed = /\/Type\s*\/ObjStm\b/g;
  for (let found = packed.exec(text); found; found = packed.exec(text)) {
    const stream = /stream\r?\n/g;
    stream.lastIndex = found.index;
    const start = stream.exec(text);
    const end = start ? text.indexOf("endstream", stream.lastIndex) : -1;
    if (!start || end < 0) return null;
    const data = bytes.subarray(stream.lastIndex, end - (text[end - 2] === "\r" ? 2 : 1));
    const width = boxWidth(await inflated(data));
    if (width !== null) return width;
  }
  return null;
}

// The first page's width in points: from its `/MediaBox` as plain text (PDFium writes the outputs'
// page dictionaries so), or packed in an object stream.
export async function pageWidth(buffer: ArrayBuffer): Promise<number> {
  const bytes = new Uint8Array(buffer);
  const text = latin1(bytes);
  return boxWidth(text) ?? (await packedWidth(bytes, text)) ?? A4_WIDTH;
}

export class PdfView {
  shown = $state<ShownPdf | null>(null);

  // The bytes' address without the page, to let go of.
  private address: string | null = null;

  // Show a PDF from its bytes at `page` (counted from 1), under `title`.
  async show(title: string, bytes: ArrayBuffer, page: number, openOutside: () => void) {
    const width = await pageWidth(bytes);
    this.close();
    this.address = URL.createObjectURL(new Blob([bytes], { type: "application/pdf" }));
    this.shown = { title, src: `${this.address}#page=${page}`, pageWidth: width, openOutside };
  }

  close = () => {
    if (this.address) URL.revokeObjectURL(this.address);
    this.address = null;
    this.shown = null;
  };
}
