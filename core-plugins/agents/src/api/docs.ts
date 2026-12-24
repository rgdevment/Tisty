import type { DocCard, FolderCard } from "tisty-api";
import { call } from "../../sdk/bridge.ts";

const PAGES_AT_MOST = 20;

async function pages<P extends { readonly next: string | null }>(
  read: (after: { after?: string }) => Promise<P>,
): Promise<P[]> {
  const all: P[] = [];
  let after: string | null = null;
  do {
    const page: P = await read(after ? { after } : {});
    all.push(page);
    after = page.next;
  } while (after && all.length < PAGES_AT_MOST);
  return all;
}

export const foldersHeld = async (): Promise<readonly FolderCard[]> =>
  (await call("docs.listFolders", {})).items;

export const docsIn = async (folder: string): Promise<DocCard[]> =>
  (await pages((after) => call("docs.list", { folder, ...after }))).flatMap((one) => one.items);

export const textOf = async (id: string): Promise<string> =>
  (await pages((after) => call("docs.get", { id, ...after }))).map((one) => one.body.text).join("");

export const openDoc = (id: string) => call("ui.open", { kind: "doc", id });
