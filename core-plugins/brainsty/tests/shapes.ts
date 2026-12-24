import type { LinkGroup, Network, Neuron } from "tisty-api";

type Named = Pick<Neuron, "id" | "kind" | "title"> & Partial<Neuron>;

export const neuronOf = (one: Named): Neuron => ({ group: null, state: null, day: null, ...one });

export const groupOf = (one: Pick<LinkGroup, "id" | "name"> & Partial<LinkGroup>): LinkGroup => ({
  color: null,
  agents: false,
  ...one,
});

type Parts = Partial<Omit<Network, "nodes">> & { nodes: readonly Named[] };

// Whole as Tisty answers it, from the parts a test speaks of.
export const networkOf = ({ nodes, ...rest }: Parts): Network => ({
  edges: [],
  near: null,
  leftOut: null,
  guessed: [],
  groups: [],
  ...rest,
  nodes: nodes.map(neuronOf),
});
