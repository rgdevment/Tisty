import { type ReactNode, useEffect, useState } from "react";
import type { AgentRow } from "../agentsSync";
import { perCount } from "../locales";
import { meterFor, unused, useSkillMeters } from "../skillMeter";
import type { RowOf } from "./AgentGroupRows";
import type { Drawn } from "./agentRows";

const ICON = 18;

const SKILL_FILE = "/skill.md";

const nameOf = (one: Drawn, rows: ReadonlyMap<string, AgentRow>): string | undefined => {
  const name = rows.get("doc" in one ? one.doc.file : (one.skill.docs[0]?.file ?? ""))?.name;
  return name?.toLowerCase().endsWith(SKILL_FILE) ? name : undefined;
};

function useIdle(drawn: readonly Drawn[], rows: ReadonlyMap<string, AgentRow>): Drawn[] {
  const { on, meters } = useSkillMeters();
  if (on !== true) return [];
  return drawn.filter((one) => {
    const name = nameOf(one, rows);
    const meter = name ? meterFor(meters, name) : undefined;
    return !!meter && unused(meter);
  });
}

function IdleLine({
  many,
  only,
  rowKey,
  rowOf,
  indent,
  onTurn,
}: Readonly<{
  many: number;
  only: boolean;
  rowKey: string;
  rowOf: RowOf;
  indent: number;
  onTurn: () => void;
}>) {
  return (
    <li>
      <button
        type="button"
        {...rowOf(rowKey)}
        aria-pressed={only}
        onClick={onTurn}
        className={`w-full truncate rounded-md py-0.5 text-left text-[11.5px] hover:bg-hover hover:text-ink ${
          only ? "text-ink" : "text-faint"
        }`}
        style={{ paddingLeft: `${indent}px` }}
      >
        {perCount("skillsUnused", many)}
      </button>
    </li>
  );
}

const keyOf = (one: Drawn): string => ("doc" in one ? one.doc.id : one.skill.key);

/// The line that narrows a section to the skills nobody used: `children` draws those `idle` keeps, or all without one.
export default function IdleSkills({
  drawn,
  rows,
  rowKey,
  rowOf,
  depth,
  step,
  children,
}: Readonly<{
  drawn: readonly Drawn[];
  rows: ReadonlyMap<string, AgentRow>;
  rowKey: string;
  rowOf: RowOf;
  depth: number;
  step: number;
  children: (idle: ((one: Drawn) => boolean) | null) => ReactNode;
}>) {
  const idle = useIdle(drawn, rows);
  const [only, setOnly] = useState(false);
  const narrowed = only && idle.length > 0;
  useEffect(() => {
    if (idle.length === 0) setOnly(false);
  }, [idle.length]);
  const keys = new Set(idle.map(keyOf));
  return (
    <>
      {idle.length > 0 && (
        <IdleLine
          many={idle.length}
          only={narrowed}
          rowKey={rowKey}
          rowOf={rowOf}
          indent={8 + depth * step + ICON}
          onTurn={() => setOnly(!narrowed)}
        />
      )}
      {children(narrowed ? (one) => keys.has(keyOf(one)) : null)}
    </>
  );
}
