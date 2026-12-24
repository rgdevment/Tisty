import { alphaOf } from "../core/guessing.ts";
import {
  type Group,
  type Network,
  type Neuron,
  type NeuronKind,
  type NodeState,
  TIES,
  type Tie,
} from "../core/network.ts";
import { KINDS } from "../core/sifting.ts";
import type { Standing } from "../core/standing.ts";
import { WIDTH } from "./graph/curves.ts";
import { lineLook, nodeLook, type Palette, rgba, type Shape } from "./graph/looks.ts";

export interface KindKey {
  kind: NeuronKind;
  shape: Shape;
  size: number;
  color: string;
}

export interface GroupKey {
  id: string;
  name: string;
  color: string;
  count: number;
}

export interface StandingKey {
  standing: Standing;
  size: number;
  color: string;
}

export interface LineKey {
  tie: Tie;
  color: string;
  size: number;
  dashed: boolean;
}

export interface Legend {
  kinds: KindKey[];
  groups: GroupKey[];
  standings: StandingKey[];
  lines: LineKey[];
  alike: { color: string; size: number } | null;
  outside: { color: string; count: number } | null;
}

const STATES: Record<Standing, NodeState | null> = {
  live: null,
  done: "done",
  archived: "archived",
};

const bare = (kind: NeuronKind): Neuron => ({
  id: "",
  kind,
  title: "",
  group: null,
  state: null,
  day: null,
});

// Each key is drawn by the same looks as the network, so the legend cannot drift from the drawing.
export function legendOf(network: Network, groups: readonly Group[], palette: Palette): Legend {
  const present = new Set(network.nodes.map((one) => one.kind));
  const kinds = KINDS.filter((kind) => present.has(kind)).map((kind) => {
    const look = nodeLook(bare(kind), undefined, palette);
    return { kind, ...look };
  });

  const counted = new Map<string, number>();
  for (const one of network.nodes)
    if (one.group) counted.set(one.group, (counted.get(one.group) ?? 0) + 1);
  const tinted = groups.flatMap((group) => {
    const count = counted.get(group.id);
    if (group.agents) return [];
    const color = group.color ? palette.hues[group.color] : undefined;
    return count && color ? [{ id: group.id, name: group.name, color, count }] : [];
  });
  tinted.sort((one, other) => other.count - one.count || one.name.localeCompare(other.name));

  const standings = (Object.keys(STATES) as Standing[]).map((standing) => {
    const look = nodeLook({ ...bare("task"), state: STATES[standing] }, undefined, palette);
    return { standing, size: look.size, color: look.color };
  });

  const tied = new Set(network.edges.map(([, , code]) => TIES[code]));
  const lines = TIES.filter((tie) => tied.has(tie)).map((tie) => {
    const look = lineLook(tie, palette);
    return { tie, color: look.color, size: look.size, dashed: look.gap > 0 };
  });

  const alike = network.guessed.length
    ? { color: rgba(palette.hues.amber, alphaOf(1)), size: WIDTH }
    : null;

  const theirs = groups.reduce(
    (sum, group) => sum + (group.agents ? (counted.get(group.id) ?? 0) : 0),
    0,
  );
  const outside =
    theirs > 0
      ? {
          color: nodeLook(bare("doc"), undefined, palette, 0, true).color,
          count: theirs,
        }
      : null;

  return { kinds, groups: tinted, standings, lines, alike, outside };
}
