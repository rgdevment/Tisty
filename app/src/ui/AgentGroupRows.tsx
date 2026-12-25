import { type ButtonHTMLAttributes, useRef, useState } from "react";
import type { Wired } from "../api/mcp";
import type { KnownAgents } from "../knownAgents";
import { tistyHookLines } from "../tistyOwn";
import Glyph from "./Glyph";
import Menu, { type Choice } from "./Menu";
import type { Anchor } from "./menuKeys";
import { TistyOwnRow } from "./TistyOwn";
import TreeSection, { type Sections } from "./TreeSection";

/// What makes a button one row of the tree: reached by the arrow keys, never a folder nor a place to drop.
export type RowOf = (key: string) => ButtonHTMLAttributes<HTMLButtonElement>;

function AddButton({
  label,
  rowKey,
  rowOf,
  onAdd,
}: Readonly<{
  label: string;
  rowKey: string;
  rowOf: RowOf;
  onAdd: (button: HTMLButtonElement) => void;
}>) {
  return (
    <button
      type="button"
      {...rowOf(rowKey)}
      onClick={(e) => onAdd(e.currentTarget)}
      aria-label={label}
      title={label}
      className="ml-auto mr-1 grid h-5 w-5 place-items-center rounded-md text-faint normal-case hover:bg-hover hover:text-ink"
    >
      <Glyph name="plus" className="h-[12px] w-[12px]" />
    </button>
  );
}

const REOPENS_MS = 200;

/// A «+» with options: straight to the only one there is, else a menu of them.
export function AddMenu({
  label,
  rowKey,
  rowOf,
  choices,
  onAdd,
}: Readonly<{
  label: string;
  rowKey: string;
  rowOf: RowOf;
  choices: Choice[];
  onAdd?: () => void;
}>) {
  const [at, setAt] = useState<Anchor | null>(null);
  const shutAt = useRef(Number.NEGATIVE_INFINITY);
  const open = (button: HTMLElement) => {
    if (choices.length < 2) return (choices[0]?.onPick ?? onAdd)?.();
    if (performance.now() - shutAt.current < REOPENS_MS) return;
    const box = button.getBoundingClientRect();
    setAt((was) => (was ? null : { x: box.left, y: box.bottom + 4, top: box.top }));
  };
  return (
    <>
      <AddButton label={label} rowKey={rowKey} rowOf={rowOf} onAdd={open} />
      {at && (
        <Menu
          at={at}
          choices={choices}
          label={label}
          onClose={() => {
            shutAt.current = performance.now();
            setAt(null);
          }}
        />
      )}
    </>
  );
}

export function AgentHeading({
  named,
  depth,
  step,
}: Readonly<{ named: string; depth: number; step: number }>) {
  return (
    <li
      className="truncate py-0.5 text-[12.5px] text-soft"
      style={{ paddingLeft: `${8 + depth * step + 4}px` }}
    >
      {named}
    </li>
  );
}

export interface TistySeeing {
  tistySkills: boolean;
  agents: readonly Wired[] | null;
  known?: KnownAgents;
  onHooks?: () => void;
}

/// What Tisty brings, in a section of its own: nothing when it brings nothing here.
export function TistySection({
  tistySkills,
  agents,
  known,
  onHooks,
  id,
  depth,
  step,
  rowOf,
  sections,
}: Readonly<
  TistySeeing & { id: string; depth: number; step: number; rowOf: RowOf; sections: Sections }
>) {
  if (!tistySkills && !(tistyHookLines(agents).length > 0 && onHooks)) return null;
  return (
    <TistyOwnRow
      depth={depth + 1}
      step={step}
      rowOf={rowOf}
      known={known}
      agents={agents}
      skillsShown={tistySkills}
      onHooks={onHooks}
      within={(rows) => (
        <TreeSection
          id={id}
          label="agentGroupTisty"
          depth={depth}
          step={step}
          rowOf={rowOf}
          sections={sections}
        >
          {rows}
        </TreeSection>
      )}
    />
  );
}
