import { alikeOf } from "./guessing.ts";
import type { Group, Network } from "./network.ts";
import { remembered } from "./remembered.ts";
import { found, hiddenBy, type Sift } from "./sifting.ts";
import { degreesOf, tiesAt, usersOf } from "./ties.ts";

const NONE: ReadonlySet<string> = new Set();

/** What the person has chosen to look at. */
export interface Looking {
  readonly picked: number | null;
  readonly query: string;
  readonly sift: Sift;
  readonly agentsShown: boolean;
}

/** What is seen of a network, worked out again only when what it depends on is other. */
export function seeing(network: Network) {
  const { nodes, edges, groups } = network;
  const agents: ReadonlySet<string> = new Set(
    groups.filter((one) => one.agents).map((one) => one.id),
  );
  const groupsById = new Map(groups.map((one) => [one.id, one]));
  const indexOf = new Map(nodes.map((one, node) => [one.id, node]));
  const degrees = degreesOf(nodes.length, edges);
  const tags = nodes
    .flatMap((one, node) => (one.kind === "tag" ? [node] : []))
    .sort((one, other) => degrees[other] - degrees[one]);

  const hiddenIn = remembered((sift: Sift, agentsShown: boolean) =>
    hiddenBy(network, sift, new Date(), agentsShown ? NONE : agents),
  );
  const hitsOf = remembered((query: string, hidden: readonly boolean[]) =>
    found(network, query, hidden),
  );
  const alikeTo = remembered((picked: number | null, hidden: readonly boolean[], shown: boolean) =>
    picked === null || !shown ? [] : alikeOf(network, picked, hidden),
  );
  const tiedTo = remembered((picked: number) => tiesAt(edges, picked));
  const usersIn = remembered((picked: number, hidden: readonly boolean[]) =>
    nodes[picked].kind === "file" ? usersOf(network, picked, hidden) : [],
  );
  const groupsShown = remembered((agentsShown: boolean): readonly Group[] =>
    agentsShown ? groups : groups.filter((one) => !one.agents),
  );
  const hidden = ({ sift, agentsShown }: Looking) => hiddenIn(sift, agentsShown);

  return {
    /** The tags, the most used first. */
    tags,
    hasAgents: nodes.some((one) => one.group !== null && agents.has(one.group)),
    isAgents: (group: string) => agents.has(group),
    groupOf: (id: string) => groupsById.get(id),
    nodeOf: (id: string) => indexOf.get(id),
    hidden,
    groups: ({ agentsShown }: Looking) => groupsShown(agentsShown),
    hits: (now: Looking) => hitsOf(now.query, hidden(now)),
    alike: (now: Looking) => alikeTo(now.picked, hidden(now), now.sift.alike),
    ties: (node: number) => degrees[node],
    tied: tiedTo,
    users: (node: number, now: Looking) => usersIn(node, hidden(now)),
  };
}

export type Seeing = ReturnType<typeof seeing>;
