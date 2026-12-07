import { useState } from "react";
import { useAsked } from "../asked";
import { openLink, revealed, taskLeft } from "../core";
import { weigh } from "../format";
import { t } from "../locales";
import RefPick from "./RefPick";

interface Props {
  task: string;
  heading?: React.ReactNode;
  onDoc?: (id: string) => void;
  onTask?: (id: string) => void;
  onError?: (problem: unknown) => void;
  /// Given only while the task is open, since a closed task's trail no longer changes.
  refers?: boolean;
  moved?: unknown;
}

const GLYPH = { doc: "▤", file: "⧉", link: "↗", named: "◈", task: "○" } as const;

export default function Left({ task, heading, onDoc, onTask, onError, refers, moved }: Props) {
  const [added, setAdded] = useState(0);
  const [adding, setAdding] = useState(false);
  const left = useAsked(() => taskLeft(task), [task, added, moved], onError, true);

  if (!left?.length && !refers) return null;

  return (
    <>
      {heading}
      {left && left.length > 0 && (
        <ul className="flex flex-col gap-1.5">
          {left.map((one) => {
            const doc = one.kind === "doc" ? one.target.replace("tisty:doc/", "") : null;
            const open = one.gone ? undefined : reach(one, doc, onDoc, onTask, onError);
            return (
              <li key={`${one.kind}-${one.target}`}>
                <button
                  type="button"
                  disabled={!open}
                  onClick={open}
                  className={`grid w-full grid-cols-[17px_minmax(0,1fr)_auto] items-baseline gap-2.5 rounded-[10px] border px-2.5 py-2 text-left ${
                    one.gone ? "border-dashed border-hair" : "border-hair"
                  } ${open ? "cursor-pointer hover:border-line" : "cursor-default"}`}
                >
                  <span aria-hidden="true" className="text-center text-[11.5px] text-faint">
                    {one.away ? "▢" : GLYPH[one.kind]}
                  </span>
                  <span
                    className={`truncate text-[12.5px] ${one.gone ? "text-faint" : "text-ink"}`}
                  >
                    {named(one)}
                  </span>
                  <span className="text-[11.5px] whitespace-nowrap text-faint">{said(one)}</span>
                </button>
              </li>
            );
          })}
        </ul>
      )}
      {refers &&
        (adding ? (
          <RefPick
            task={task}
            onAdded={() => {
              setAdding(false);
              setAdded((n) => n + 1);
            }}
            onCancel={() => setAdding(false)}
            onError={onError}
          />
        ) : (
          <button
            type="button"
            onClick={() => setAdding(true)}
            className="mt-1.5 rounded-md px-2.5 py-1 text-left text-[11.5px] text-faint hover:bg-hover hover:text-ink"
          >
            + {t("referAdd")}
          </button>
        ))}
    </>
  );
}

type One = NonNullable<ReturnType<typeof useAsked<Awaited<ReturnType<typeof taskLeft>>>>>[number];

/// A named reference points at nothing this program can open, so it stays inert on purpose.
function reach(
  one: One,
  doc: string | null,
  onDoc?: (id: string) => void,
  onTask?: (id: string) => void,
  onError?: (problem: unknown) => void,
): (() => void) | undefined {
  const slip = (problem: unknown) => onError?.(problem);
  if (doc) return onDoc ? () => onDoc(doc) : undefined;
  if (one.kind === "task") {
    const id = one.target.replace("tisty:task/", "").split("#")[0];
    return onTask ? () => onTask(id) : undefined;
  }
  if (one.kind === "link") return () => void openLink(one.target).catch(slip);
  if (one.kind === "file") return () => void revealed(decodeURI(one.target)).catch(slip);
  return undefined;
}

export function named(one: One): string {
  if (one.label) return one.label.replace(/\\([[\]\\])/g, "$1");
  if (one.kind === "link") {
    try {
      const at = new URL(one.target);
      return `${at.host}${at.pathname === "/" ? "" : at.pathname}`;
    } catch {
      return one.target;
    }
  }
  if (one.kind === "file") return one.target.split("/").pop() ?? one.target;
  return one.target;
}

function said(one: One): string {
  if (one.gone) return t("leftGone");
  if (one.away) return t("leftAway");
  if (one.kind === "file") return one.bytes === undefined ? "" : weigh(one.bytes);
  if (one.kind === "link") return t("leftLink");
  if (one.kind === "task") return t("leftTask");
  return "";
}
