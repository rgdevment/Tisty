const PARTS = [
  [48, 12],
  [82, 26],
  [86, 60],
  [56, 82],
  [20, 70],
  [12, 34],
  [48, 47],
] as const;

const LINKS = [
  [5, 0],
  [0, 1],
  [0, 6],
  [1, 2],
  [6, 2],
  [6, 4],
  [2, 3],
  [3, 4],
  [4, 5],
] as const;

/** Parts that join one after another into a network, for a wait whose end nobody knows. */
export default function Joining() {
  return (
    <svg className="joining" viewBox="0 0 96 96" width="72" height="72" aria-hidden="true">
      {LINKS.map(([from, to], at) => (
        <line
          key={`${from}-${to}`}
          pathLength={1}
          x1={PARTS[from][0]}
          y1={PARTS[from][1]}
          x2={PARTS[to][0]}
          y2={PARTS[to][1]}
          style={{ animationDelay: `${at * 0.14}s` }}
        />
      ))}
      {PARTS.map(([x, y], at) => (
        <circle key={`${x}-${y}`} cx={x} cy={y} r={at === 6 ? 6 : 4.5} />
      ))}
    </svg>
  );
}
