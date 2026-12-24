import type { LinkCard, LinkGroup } from "tisty-api";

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

/** A folder or a list as the person has it. */
export type Named = Pick<Group, "id" | "name" | "color">;
