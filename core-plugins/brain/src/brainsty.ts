import type { FileFacts, LinkCard, Network } from "tisty-api";
import { call } from "./bridge";

export type { FileFacts, Guess, LeftOut, Near, Network, Neuron, NeuronKind } from "tisty-api";

export type Card = LinkCard;

// The core sends each line's kind as its place in this list.
export const TIES = ["cite", "mention", "structure", "tag", "uses"] as const;

export type Tie = (typeof TIES)[number];

export interface Group {
  id: string;
  name: string;
  color?: string | null;
  agents?: boolean;
}

export const OPENED = "brainsty-opened";

export const brainNetwork = (near?: string): Promise<Network | null> =>
  call("links.network", near === undefined ? {} : { near });

export const brainCard = (id: string): Promise<Card | null> => call("links.card", { id });

// A file the plugin cannot see is refused, which the card reads as nothing to tell.
export const brainFile = (id: string): Promise<FileFacts | null> =>
  call("files.facts", { id }).catch(() => null);

export const groupsOf = (network: Network): readonly Group[] => network.groups ?? [];
