import type { Position as Side } from "@xyflow/system";

// The sides and the stepped lines of React Flow, number by number: what only looks at a diagram draws it without the library.
export type Position = Side;
export const Position = { Left: "left", Top: "top", Right: "right", Bottom: "bottom" } as {
  readonly [Name in keyof typeof Side]: (typeof Side)[Name];
};

interface Point {
  readonly x: number;
  readonly y: number;
}

interface Step {
  readonly sourceX: number;
  readonly sourceY: number;
  readonly sourcePosition: Position;
  readonly targetX: number;
  readonly targetY: number;
  readonly targetPosition: Position;
  readonly borderRadius: number;
  readonly offset: number;
  readonly centerX?: number;
  readonly centerY?: number;
}

const AHEAD: Readonly<Record<Position, Point>> = {
  left: { x: -1, y: 0 },
  right: { x: 1, y: 0 },
  top: { x: 0, y: -1 },
  bottom: { x: 0, y: 1 },
};

const away = (from: Point, way: Point, by: number): Point => ({
  x: from.x + way.x * by,
  y: from.y + way.y * by,
});

// Leaving and arriving face to face, or back to back: the line crosses halfway, or where it is told.
function crossing(from: Point, to: Point, along: "x" | "y", facing: boolean, step: Step) {
  const { centerX, centerY } = step;
  const center =
    along === "x"
      ? { x: centerX ?? from.x + (to.x - from.x) * 0.5, y: centerY ?? (from.y + to.y) / 2 }
      : { x: centerX ?? (from.x + to.x) / 2, y: centerY ?? from.y + (to.y - from.y) * 0.5 };
  const upright = [
    { x: center.x, y: from.y },
    { x: center.x, y: to.y },
  ];
  const level = [
    { x: from.x, y: center.y },
    { x: to.x, y: center.y },
  ];
  return { center, turns: facing === (along === "x") ? upright : level };
}

// Both on the same side and closer than the gap: one of the two ends keeps nearer, so the line does not fold over itself.
function closer(step: Step, along: "x" | "y", from: Point, to: Point, onward: boolean) {
  const start = { x: step.sourceX, y: step.sourceY };
  const end = { x: step.targetX, y: step.targetY };
  const apart = Math.abs(start[along] - end[along]);
  if (step.sourcePosition !== step.targetPosition || apart > step.offset) return { from, to };
  const by = Math.min(step.offset - 1, step.offset - apart);
  const back = (gapped: Point, at: Point): Point => ({
    ...gapped,
    [along]: gapped[along] + (gapped[along] > at[along] ? -1 : 1) * by,
  });
  return onward ? { from: back(from, start), to } : { from, to: back(to, end) };
}

// Any other pair of sides: one turn, at the corner that does not go back over either shape.
function corner(step: Step, along: "x" | "y", from: Point, to: Point, onward: boolean): Point {
  const underStart = { x: from.x, y: to.y };
  const underEnd = { x: to.x, y: from.y };
  const leaving = AHEAD[step.sourcePosition];
  const arriving = AHEAD[step.targetPosition];
  if (step.sourcePosition !== step.targetPosition) {
    const across = along === "x" ? "y" : "x";
    const alike = leaving[along] === arriving[across];
    const past = from[across] > to[across];
    const short = from[across] < to[across];
    const folds =
      leaving[along] === 1
        ? (!alike && past) || (alike && short)
        : (!alike && short) || (alike && past);
    if (folds) return along === "x" ? underStart : underEnd;
  }
  return onward === (along === "x") ? underEnd : underStart;
}

function turning(step: Step, along: "x" | "y", from: Point, to: Point, onward: boolean) {
  const turn = corner(step, along, from, to, onward);
  const ends = closer(step, along, from, to, onward);
  const wide = Math.max(Math.abs(ends.from.x - turn.x), Math.abs(ends.to.x - turn.x));
  const tall = Math.max(Math.abs(ends.from.y - turn.y), Math.abs(ends.to.y - turn.y));
  const center =
    wide >= tall
      ? { x: (ends.from.x + ends.to.x) / 2, y: turn.y }
      : { x: turn.x, y: (ends.from.y + ends.to.y) / 2 };
  return { ...ends, center, turns: [turn] };
}

const inLine = (a: Point, b: Point, c: Point): boolean =>
  (a.x === b.x && b.x === c.x && (b.y - a.y) * (c.y - b.y) >= 0) ||
  (a.y === b.y && b.y === c.y && (b.x - a.x) * (c.x - b.x) >= 0);

function pointsOf(step: Step): { points: Point[]; center: Point } {
  const start = { x: step.sourceX, y: step.sourceY };
  const end = { x: step.targetX, y: step.targetY };
  const leaving = AHEAD[step.sourcePosition];
  const arriving = AHEAD[step.targetPosition];
  const from = away(start, leaving, step.offset);
  const to = away(end, arriving, step.offset);
  const along = leaving.x === 0 ? "y" : "x";
  const onward = leaving[along] === (from[along] < to[along] ? 1 : -1);
  const line =
    leaving[along] * arriving[along] === -1
      ? { from, to, ...crossing(from, to, along, onward, step) }
      : turning(step, along, from, to, onward);
  const points: Point[] = [];
  for (const point of [start, line.from, ...line.turns, line.to, end]) {
    const [a, b] = points.slice(-2);
    if (b && inLine(a, b, point)) points.pop();
    points.push(point);
  }
  return { points, center: line.center };
}

const length = (a: Point, b: Point): number => Math.sqrt((b.x - a.x) ** 2 + (b.y - a.y) ** 2);

function bend(a: Point, b: Point, c: Point, radius: number): string {
  const { x, y } = b;
  if ((a.x === x && x === c.x) || (a.y === y && y === c.y)) return `L${x} ${y}`;
  const by = Math.min(length(a, b) / 2, length(b, c) / 2, radius);
  if (a.y === y)
    return `L ${x + by * (a.x < c.x ? -1 : 1)},${y}Q ${x},${y} ${x},${y + by * (a.y < c.y ? 1 : -1)}`;
  return `L ${x},${y + by * (a.y < c.y ? -1 : 1)}Q ${x},${y} ${x + by * (a.x < c.x ? 1 : -1)},${y}`;
}

/** A line of straight runs with round corners, as an SVG path, and the middle where its words go. */
export function getSmoothStepPath(step: Step): [path: string, labelX: number, labelY: number] {
  const { points, center } = pointsOf(step);
  const [first] = points;
  const last = points[points.length - 1];
  const bends = points
    .slice(1, -1)
    .map((point, at) => bend(points[at], point, points[at + 2], step.borderRadius));
  return [`M${first.x} ${first.y}${bends.join("")}L${last.x} ${last.y}`, center.x, center.y];
}
