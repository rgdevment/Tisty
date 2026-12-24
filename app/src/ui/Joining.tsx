const PARTS = [
  [10, 34, 3],
  [30, 18, 4.5],
  [50, 30, 3.5],
  [74, 12, 3],
  [62, 45, 2.5],
] as const;

const LINKS = [
  [0, 1],
  [1, 2],
  [2, 3],
  [2, 4],
] as const;

const APART_S = 0.25;

const LOOK = `
.joining line {
  stroke: var(--tisty-accent);
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-dasharray: 1;
  opacity: 0.7;
}
.joining circle {
  fill: var(--tisty-accent);
}
@media (prefers-reduced-motion: no-preference) {
  .joining line {
    animation: joining-link 3s cubic-bezier(0.4, 0, 0.2, 1) infinite both;
  }
}
@keyframes joining-link {
  0% {
    stroke-dashoffset: 1;
    opacity: 0;
  }
  4% {
    opacity: 0.7;
  }
  22%,
  60% {
    stroke-dashoffset: 0;
    opacity: 0.7;
  }
  74%,
  100% {
    stroke-dashoffset: 0;
    opacity: 0;
  }
}
`;

/** Parts that join one after another and never close, for a wait whose end nobody knows. */
export default function Joining() {
  return (
    <svg className="joining" viewBox="0 0 84 52" width="84" height="52" aria-hidden="true">
      <style>{LOOK}</style>
      {LINKS.map(([from, to], at) => (
        <line
          key={`${from}-${to}`}
          pathLength={1}
          x1={PARTS[from][0]}
          y1={PARTS[from][1]}
          x2={PARTS[to][0]}
          y2={PARTS[to][1]}
          style={{ animationDelay: `${at * APART_S}s` }}
        />
      ))}
      {PARTS.map(([x, y, r]) => (
        <circle key={`${x}-${y}`} cx={x} cy={y} r={r} />
      ))}
    </svg>
  );
}
