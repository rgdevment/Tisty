import { call } from "../../sdk/bridge.ts";
import type { Card, FileFacts, Network } from "../core/network.ts";

export const networkNear = (near?: string): Promise<Network | null> =>
  call("links.getNetwork", near === undefined ? {} : { near });

export const cardOf = (id: string): Promise<Card | null> => call("links.getCard", { id });

// A file the plugin cannot see is refused, which the card reads as nothing to tell.
export const fileOf = (id: string): Promise<FileFacts | null> =>
  call("links.getFile", { id }).catch(() => null);
