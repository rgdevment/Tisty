import type { AgentLine as Line } from "tisty-api";

const MARK = { same: " ", tisty: "−", file: "+" } as const;
const TONE = { same: "text-soft", tisty: "text-hue-red", file: "text-hue-green" } as const;

export default function Lines({
  lines,
  gone,
  came,
}: Readonly<{ lines: readonly Line[]; gone: string; came: string }>) {
  return (
    <div className="mt-2 rounded-[10px] border border-hair">
      <div className="flex flex-wrap gap-x-4 border-b border-hair px-3 py-1.5 text-[11.5px]">
        <span className="text-hue-red">− {gone}</span>
        <span className="text-hue-green">+ {came}</span>
      </div>
      <pre className="scroller m-0 max-h-80 overflow-auto px-3 py-2 font-mono text-[11.5px] leading-relaxed whitespace-pre-wrap [overflow-wrap:anywhere]">
        {lines.map((line, n) => (
          <span
            // biome-ignore lint/suspicious/noArrayIndexKey: a compared line is told once and never moves
            key={`${n}-${line.side}`}
            className={`block ${TONE[line.side]}`}
          >
            {MARK[line.side]} {line.text}
          </span>
        ))}
      </pre>
    </div>
  );
}
