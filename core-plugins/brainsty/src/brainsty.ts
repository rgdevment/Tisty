import type { FileFacts, LinkCard, LinkGroup, Network } from "tisty-api";
import { call } from "./bridge";

export type {
  FileFacts,
  Guess,
  LeftOut,
  Near,
  Network,
  Node as Neuron,
  NodeKind as NeuronKind,
  NodeState,
} from "tisty-api";

export type Card = LinkCard;

// The core sends each line's kind as its place in this list.
export const TIES = ["cite", "mention", "structure", "tag", "uses"] as const;

export type Tie = (typeof TIES)[number];

export type Group = LinkGroup;

export const OPENED = "brainsty-opened";

export const brainNetwork = (near?: string): Promise<Network | null> =>
  call("links.getNetwork", near === undefined ? {} : { near });

export const brainCard = (id: string): Promise<Card | null> => call("links.getCard", { id });

// A file the plugin cannot see is refused, which the card reads as nothing to tell.
export const brainFile = (id: string): Promise<FileFacts | null> =>
  call("links.getFile", { id }).catch(() => null);

export const groupsOf = (network: Network): readonly Group[] => network.groups;
