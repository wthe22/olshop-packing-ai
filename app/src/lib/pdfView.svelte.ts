// The output the app's own viewer shows (`PdfViewer`): its bytes as an address the web view's PDF
// viewer opens, at a page of it. The address is let go when the viewer closes or shows another.

export interface ShownPdf {
  day: string;
  file: string;
  // What the viewer's frame loads: the bytes' address and the page it opens at, `#page=3`.
  src: string;
}

export class PdfView {
  shown = $state<ShownPdf | null>(null);

  // The bytes' address without the page, to let go of.
  private address: string | null = null;

  // Show output `file` of `day` from its bytes, at `page` (counted from 1).
  show(day: string, file: string, bytes: ArrayBuffer, page: number) {
    this.close();
    this.address = URL.createObjectURL(new Blob([bytes], { type: "application/pdf" }));
    this.shown = { day, file, src: `${this.address}#page=${page}` };
  }

  close = () => {
    if (this.address) URL.revokeObjectURL(this.address);
    this.address = null;
    this.shown = null;
  };
}
