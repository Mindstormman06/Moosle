import { getDocument, GlobalWorkerOptions, type PDFDocumentProxy } from "pdfjs-dist/legacy/build/pdf.mjs";
import workerUrl from "pdfjs-dist/legacy/build/pdf.worker.min.mjs?url";

// pdf.js parses in a worker the app serves itself, which the window's content policy allows.
GlobalWorkerOptions.workerSrc = workerUrl;

export type { PDFDocumentProxy };

// Opens a PDF from its bytes. WebAssembly stays off, since the content policy
// doesn't allow compiling it; pdf.js decodes images in JavaScript instead.
export async function openPdf(data: ArrayBuffer): Promise<PDFDocumentProxy> {
  return getDocument({ data: new Uint8Array(data), useWasm: false }).promise;
}

// Lets go of a PDF and the worker's copy of it.
export async function closePdf(pdf: PDFDocumentProxy): Promise<void> {
  await pdf.loadingTask.destroy();
}
