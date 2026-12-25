import { type Neuron, TIES, type Tie } from "./network.ts";

const USES = TIES.indexOf("uses");

export function usersOf(
  network: { nodes: readonly Neuron[]; edges: readonly (readonly number[])[] },
  file: number,
  hidden: readonly boolean[],
): Neuron[] {
  const users = network.edges.flatMap(([from, to, code]) =>
    code === USES && to === file && !hidden[from] ? [network.nodes[from]] : [],
  );
  return users.sort((one, other) => one.title.localeCompare(other.title));
}

export function tiesAt(edges: readonly (readonly number[])[], node: number): [Tie, number][] {
  const counts = new Map<Tie, number>();
  for (const [from, to, code] of edges) {
    const tie = TIES[code];
    if (tie && (from === node || to === node)) counts.set(tie, (counts.get(tie) ?? 0) + 1);
  }
  return TIES.flatMap((tie) => (counts.has(tie) ? [[tie, counts.get(tie) ?? 0]] : []));
}

export function degreesOf(count: number, edges: readonly (readonly number[])[]): number[] {
  const degrees = new Array<number>(count).fill(0);
  for (const [from, to] of edges) {
    if (from < count) degrees[from]++;
    if (to < count) degrees[to]++;
  }
  return degrees;
}
