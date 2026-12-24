import { call, Refused } from "../../sdk/bridge.ts";
import type { Card, FileFacts, Named, Network } from "../core/network.ts";

export const networkNear = (near?: string): Promise<Network | null> =>
  call("links.getNetwork", near === undefined ? {} : { near });

/** The folders and lists as the person has them now. */
export const groupsNow = async (): Promise<readonly Named[]> => {
  const [folders, lists] = [await call("docs.listFolders", {}), await call("tasks.listLists", {})];
  return [...folders.items, ...lists.items];
};

export const cardOf = (id: string): Promise<Card | null> => call("links.getCard", { id });

export const fileOf = (id: string): Promise<FileFacts | null> =>
  call("links.getFile", { id }).catch((error: unknown) => {
    // One that is not there, or that the plugin may not see: there is nothing to tell of it.
    if (error instanceof Refused && error.why === "missing") return null;
    throw error;
  });
