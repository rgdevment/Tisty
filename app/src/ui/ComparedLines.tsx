import { useEffect, useRef } from "react";
import type { Line } from "../agentsSync";

interface Props {
  readonly lines: readonly Line[];
  readonly gone: string;
  readonly came: string;
  readonly tall?: boolean;
  // Opens at the first line that changes, however far down it is.
  readonly jumps?: boolean;
}

const MARK = { same: " ", tisty: "−", file: "+" } as const;
const TONE = { same: "text-soft", tisty: "text-hue-red", file: "text-hue-green" } as const;

export default function ComparedLines({ lines, gone, came, tall, jumps }: Props) {
  const box = useRef<HTMLPreElement>(null);
  const first = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    if (!jumps || !box.current || !first.current) return;
    box.current.scrollTop =
      first.current.offsetTop - box.current.offsetTop - box.current.clientHeight / 3;
  }, [jumps]);
  const firstMoved = lines.findIndex((line) => line.side !== "same");
  return (
    <div className="mt-3 rounded-[10px] border border-hair">
      <div className="flex gap-4 border-b border-hair px-3 py-1.5 text-[11.5px] text-faint">
        <span className="text-hue-red">− {gone}</span>
        <span className="text-hue-green">+ {came}</span>
      </div>
      <pre
        ref={box}
        className={`${tall ? "max-h-[55vh]" : "max-h-64"} overflow-auto px-3 py-2 font-mono text-[11.5px] leading-relaxed whitespace-pre-wrap [overflow-wrap:anywhere]`}
      >
        {lines.map((line, n) => (
          <span
            // biome-ignore lint/suspicious/noArrayIndexKey: a compared line is told once and never moves
            key={`${n}-${line.side}`}
            ref={n === firstMoved ? first : undefined}
            className={`block ${TONE[line.side]}`}
          >
            {MARK[line.side]} {line.text}
          </span>
        ))}
      </pre>
    </div>
  );
}
