import type { DroppedDocumentInput } from "../types/firstPass";

export const DESKTOP_DOC_EXTENSIONS = ["pdf", "xlsx", "xls", "csv", "txt"];

function isBinaryHeader(head: Uint8Array): boolean {
  const isPdf =
    head[0] === 0x25 &&
    head[1] === 0x50 &&
    head[2] === 0x44 &&
    head[3] === 0x46;
  const isZip = head[0] === 0x50 && head[1] === 0x4b;
  return isPdf || isZip;
}

/** Reads browser-dropped text/CSV files and flags binary PDF/XLSX files for desktop handling. */
export async function readBrowserDroppedFiles(fileList: FileList): Promise<{
  readonly docs: readonly DroppedDocumentInput[];
  readonly skippedBinary: readonly string[];
}> {
  const docs: DroppedDocumentInput[] = [];
  const skippedBinary: string[] = [];
  for (const file of Array.from(fileList)) {
    const head = new Uint8Array(await file.slice(0, 4).arrayBuffer());
    if (isBinaryHeader(head)) {
      skippedBinary.push(file.name);
      continue;
    }
    docs.push({ filename: file.name, text: await file.text() });
  }
  return { docs, skippedBinary };
}

/** Builds a clear status notice for binary PDF/Excel files based on desktop vs. browser context. */
export function buildBinaryDropNotice(
  inDesktop: boolean,
  hasRoot: boolean,
  files: readonly string[],
): string {
  const names = files.join(", ");
  if (inDesktop && !hasRoot) {
    return `Choose your tax folder in Guided Setup or Storage first to organize binary PDF/Excel files (${names}) locally.`;
  }
  if (inDesktop) {
    return `Click "Upload messy files" to select PDF or Excel files (${names}) from disk so Levi can read and copy them into your tax vault.`;
  }
  return `Binary PDF/Excel parsing (${names}) runs natively in the desktop app. In the browser workspace, upload text or CSV tax statements.`;
}
