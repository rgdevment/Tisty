import type { Neuron, NodeState } from "./network.ts";

export type Standing = "live" | "done" | "archived";

const LIVE = new Set<NodeState>(["open", "said-done", "said-dropped"]);

export const standingOf = (neuron: Neuron): Standing => {
  if (!neuron.state || LIVE.has(neuron.state)) return "live";
  return neuron.state === "done" ? "done" : "archived";
};
