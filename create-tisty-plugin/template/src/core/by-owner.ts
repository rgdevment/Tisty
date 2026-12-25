import type { TaskCard } from "tisty-api";

const isAgents = ({ owner }: TaskCard) => owner === "agent";

export interface Owned {
  readonly person: readonly TaskCard[];
  readonly agents: readonly TaskCard[];
}

/** What waits for the person and what waits for their agents, each in the order it came. */
export const byOwner = (tasks: readonly TaskCard[]): Owned => ({
  person: tasks.filter((task) => !isAgents(task)),
  agents: tasks.filter(isAgents),
});
