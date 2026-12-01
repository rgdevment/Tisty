import type { KeyboardEvent, ReactNode } from "react";
import type { Filed, Folded } from "../core";
import { fill, t } from "../locales";
import type { RowOf } from "./AgentGroupRows";
import Grip from "./TreeGrip";

export interface Shelf {
  readonly key: string;
  readonly name: string;
  readonly folder?: Folded;
  readonly nodes: Shelf[];
  readonly docs: Filed[];
}

const childOf = (at: Shelf, key: string, made: () => Shelf): Shelf => {
  const found = at.nodes.find((one) => one.key === key);
  if (found) return found;
  const born = made();
  at.nodes.push(born);
  return born;
};

export const shelvesOf = (
  docs: readonly Filed[],
  pathOf: (doc: Filed) => string[],
  folderNamed: (id: string) => Folded | undefined,
  shownOf: (folder: Folded) => string,
): Shelf => {
  const top: Shelf = { key: "", name: "", nodes: [], docs: [] };
  for (const doc of docs) {
    const path = pathOf(doc);
    const was = doc.folderWas ?? [];
    let at = top;
    path.forEach((id, step) => {
      const folder = folderNamed(id);
      if (!folder) return;
      const key = path.slice(0, step + 1).join("/");
      at = childOf(at, key, () => ({ key, name: shownOf(folder), folder, nodes: [], docs: [] }));
    });
    if (!path.length)
      was.forEach((name, step) => {
        const key = `lost:${was
          .slice(0, step + 1)
          .map(encodeURIComponent)
          .join("/")}`;
        at = childOf(at, key, () => ({ key, name, nodes: [], docs: [] }));
      });
    at.docs.push(doc);
  }
  return top;
};

export default function TraceRow({
  id,
  name,
  mark,
  why,
  depth,
  step,
  spine,
  closed,
  onTurn,
  rowOf,
  children,
}: Readonly<{
  id: string;
  name: string;
  mark: ReactNode;
  why: string;
  depth: number;
  step: number;
  spine: number;
  closed: boolean;
  onTurn: () => void;
  rowOf: RowOf;
  children: ReactNode;
}>) {
  const holds = `holds-${id}`;
  const row = rowOf(id);
  const label = fill(closed ? "openFolder" : "closeFolder", name);
  const keyed = (e: KeyboardEvent<HTMLButtonElement>) => {
    if ((e.key === "ArrowLeft" && !closed) || (e.key === "ArrowRight" && closed)) {
      e.preventDefault();
      return onTurn();
    }
    row.onKeyDown?.(e);
  };
  return (
    <li className="relative">
      <div
        className="group/row flex items-center rounded-md has-[:focus-visible]:bg-hover"
        title={why}
      >
        <Grip at={8 + depth * step} open={!closed} label={label} controls={holds} onPress={onTurn}>
          {mark}
        </Grip>
        <button
          type="button"
          {...row}
          onKeyDown={keyed}
          onClick={onTurn}
          aria-expanded={!closed}
          aria-controls={holds}
          aria-label={`${name} — ${t("folderTrace")}`}
          className="flex min-w-0 flex-1 items-center gap-1.5 py-1 pl-1.5 text-left text-[13px] text-faint"
        >
          <span className="truncate">{name}</span>
          <span className="ml-auto shrink-0 pr-1 text-[10.5px] opacity-0 transition-opacity group-hover/row:opacity-100 motion-reduce:transition-none">
            {t("folderTrace")}
          </span>
        </button>
      </div>
      {!closed && (
        <span
          aria-hidden="true"
          className="absolute bottom-1 w-px bg-hair"
          style={{ left: `${spine + depth * step}px`, top: "26px" }}
        />
      )}
      {!closed && <ul id={holds}>{children}</ul>}
    </li>
  );
}
