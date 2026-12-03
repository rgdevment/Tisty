import type { Found, List, Snapshot, Whole } from "../core";
import { t } from "../locales";
import { keepOnly, onlyKept } from "../only";
import {
  type Chosen,
  LAYERS,
  layerCount,
  layerWord,
  SLICES,
  type Slice,
  STANDINGS,
} from "../views";
import Axis from "./Axis";
import Cover from "./Cover";
import Only, { type Choice, type OnlyWords } from "./Only";
import Tally from "./Tally";

const sliceWord = (slice: Slice) =>
  slice === "today"
    ? ("today" as const)
    : slice === "upcoming"
      ? ("upcoming" as const)
      : slice === "repeating"
        ? ("repeating" as const)
        : slice === "overdue"
          ? ("sliceOverdue" as const)
          : slice === "late"
            ? ("sliceLate" as const)
            : slice === "said"
              ? ("agentBand" as const)
              : ("sliceAll" as const);

const counted = (counts: Snapshot["counts"], key: string, chosen: Chosen) =>
  chosen.wholes?.length
    ? chosen.wholes.reduce((sum, whole) => sum + (counts[`${key}^${whole}`] ?? 0), 0)
    : chosen.lists?.length
      ? chosen.lists.reduce((sum, list) => sum + (counts[`${key}@${list}`] ?? 0), 0)
      : counts[key];

const PROJECTS: OnlyWords = {
  none: "onlyWhole",
  many: "wholesAre",
  clear: "onlyWholeClear",
  drop: "wholeDrop",
};

// The projects still under way, and any chosen one even after it closed, so it can be let go.
export const projects = (wholes: Record<string, Whole> | undefined, chosen: string[]): Choice[] =>
  Object.entries(wholes ?? {})
    .filter(([id, one]) => one.working || chosen.includes(id))
    .map(([id, one]) => ({ id, name: one.title }))
    .sort((a, b) => a.name.localeCompare(b.name));

interface Steering {
  chosen: Chosen;
  counts: Snapshot["counts"];
  setChosen: (chosen: Chosen) => void;
  setSelected: (id: string | undefined) => void;
}

export function SliceBar({
  chosen,
  counts,
  lists,
  wholes,
  setChosen,
  setSelected,
}: Steering & { lists: List[]; wholes?: Record<string, Whole> }) {
  const standing = STANDINGS.find((one) => one === chosen.slice);
  const waiting = chosen.slice === "said" || Boolean(counted(counts, "said", chosen));
  const shown = [...(standing ? [standing] : []), ...SLICES, ...(waiting ? ["said" as const] : [])];
  return (
    <div className="flex gap-1 px-2.5 pb-1">
      {shown.map((slice) => {
        const on = (chosen.slice ?? "today") === slice;
        const many = counted(counts, slice === "today" ? "tasks" : slice, chosen);
        const spoken = slice === "said";
        return (
          <button
            key={slice}
            type="button"
            aria-pressed={on}
            onClick={() => {
              setSelected(undefined);
              if (SLICES.includes(slice)) window.localStorage.setItem("tisty.slice", slice);
              setChosen({ named: "tasks", slice, lists: chosen.lists, wholes: chosen.wholes });
            }}
            className={`rounded-full border px-2.5 py-0.5 text-[11.5px] ${
              on ? "border-ink bg-ink text-bg" : "border-line text-faint hover:text-soft"
            }`}
          >
            {spoken && (
              <span aria-hidden="true" className={`mr-1 ${on ? "" : "text-hue-teal"}`}>
                ◆
              </span>
            )}
            {t(sliceWord(slice))}
            {many ? <span className="ml-1 tabular-nums opacity-70">{many}</span> : null}
          </button>
        );
      })}
      <Only
        lists={lists}
        chosen={chosen.lists ?? []}
        onChange={(lists) => {
          setSelected(undefined);
          keepOnly(lists);
          setChosen({ ...chosen, named: "tasks", lists, wholes: undefined });
        }}
      />
      <Only
        lists={projects(wholes, chosen.wholes ?? [])}
        chosen={chosen.wholes ?? []}
        words={PROJECTS}
        onChange={(picked) => {
          setSelected(undefined);
          // One way of narrowing at a time, so the counts beside each slice stay true;
          // the lists kept aside come back when the project goes.
          const some = picked.length > 0;
          setChosen({
            ...chosen,
            named: "tasks",
            wholes: some ? picked : undefined,
            lists: some ? undefined : chosen.wholes?.length ? onlyKept() : chosen.lists,
          });
        }}
      />
    </div>
  );
}

export function ArchiveBar({
  chosen,
  counts,
  found,
  setChosen,
  setSelected,
  setFound,
  fail,
}: Steering & {
  found: Found | null;
  setFound: (found: Found | null) => void;
  fail: (problem: unknown) => void;
}) {
  return (
    <>
      {found === null && !chosen.folded && <Cover onError={fail} />}
      {found === null && !chosen.folded && <Tally counts={counts} onError={fail} />}
      <fieldset className="flex flex-wrap items-center gap-1 px-2.5 pb-1">
        <legend className="sr-only">{t("archiveShowing")}</legend>
        {LAYERS.map((layer) => {
          const on = !chosen.folded && (chosen.layer ?? "story") === layer;
          const many = counts[layerCount(layer)];
          return (
            <button
              key={layer}
              type="button"
              aria-pressed={on}
              onClick={() => {
                setSelected(undefined);
                setFound(null);
                setChosen({ named: "archive", layer });
              }}
              className={`rounded-full border px-2.5 py-0.5 text-[11.5px] ${
                on ? "border-ink bg-ink text-bg" : "border-line text-faint hover:text-soft"
              }`}
            >
              {t(layerWord(layer))}
              {many ? <span className="ml-1 tabular-nums opacity-70">{many}</span> : null}
            </button>
          );
        })}
        {counts.folded || chosen.folded ? (
          <button
            type="button"
            aria-pressed={chosen.folded === true}
            title={chosen.folded ? t("backToArchive") : undefined}
            onClick={() => {
              setSelected(undefined);
              setFound(null);
              setChosen({ named: "archive", folded: !chosen.folded });
            }}
            className={`rounded-full border px-2.5 py-0.5 text-[11.5px] ${
              chosen.folded ? "border-ink bg-ink text-bg" : "border-line text-faint hover:text-soft"
            }`}
          >
            {t("hiddenOnes")}
            {counts.folded ? (
              <span className="ml-1 tabular-nums opacity-70">{counts.folded}</span>
            ) : null}
          </button>
        ) : null}
        {!chosen.folded && (chosen.layer ?? "story") !== "routine" && (
          <>
            <span className="mx-1.5 h-3.5 w-px bg-hair" />
            <Axis
              axis={chosen.axis ?? "time"}
              onChange={(axis) => {
                setSelected(undefined);
                setChosen({ ...chosen, named: "archive", axis, folded: false });
              }}
            />
          </>
        )}
      </fieldset>
    </>
  );
}
