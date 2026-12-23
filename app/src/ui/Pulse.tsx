import type { Coming, Habit, List } from "../core";
import { t } from "../locales";
import { QUADRANTS, said, tint } from "../quadrants";
import type { RightBar } from "../windowLook";
import Ahead, { WEEK } from "./Ahead";
import SideFrame from "./SideFrame";

interface Props {
  shape: RightBar;
  className?: string;
  counts: Record<string, number>;
  lists: List[];
  ahead: Coming[];
  routines: Habit[];
  papers: number;
  onList: (id: string) => void;
  onQuadrants: () => void;
  onOpen: (task: string) => void;
}

const HELD = "px-4 pt-2 pb-3.5";

export default function Pulse({
  shape,
  className,
  counts,
  lists,
  ahead,
  routines,
  papers,
  onList,
  onQuadrants,
  onOpen,
}: Props) {
  const held = lists
    .filter((one) => counts[one.id])
    .sort((a, b) => (counts[b.id] ?? 0) - (counts[a.id] ?? 0));
  const others = (
    [
      ["sliceAll", counts.all],
      ["noList", counts.inbox],
      ["pulseUndated", counts.undated],
      ["repeating", counts.routines],
      ["archived", counts.archive],
      ["docs", papers],
    ] as const
  ).map(([key, many]) => <Line key={key} said={t(key)} many={many ?? 0} />);

  return (
    <SideFrame
      shape={shape}
      label={t("upcoming")}
      className={className}
      groups={[
        {
          key: "upcoming",
          label: t("upcoming"),
          glyph: "calendar",
          body: (
            <div className={HELD}>
              <Ahead coming={ahead} routines={routines} days={WEEK} onOpen={onOpen} />
            </div>
          ),
        },
        {
          key: "lists",
          label: t("lists"),
          glyph: "list",
          hint: `${t("lists")} · ${t("pulseElse")}`,
          body: (
            <div className={HELD}>
              {held.map((one) => (
                <Line
                  key={one.id}
                  said={one.name}
                  many={counts[one.id] ?? 0}
                  onPick={() => onList(one.id)}
                />
              ))}
              <p
                className={`pb-0.5 text-[11.5px] text-faint ${held.length > 0 ? "mt-2 border-t border-hair pt-2.5" : ""}`}
              >
                {t("pulseElse")}
              </p>
              {others}
            </div>
          ),
        },
        {
          key: "quadrants",
          label: t("quadrants"),
          glyph: "gridview",
          folds: true,
          body: (
            <div className={HELD}>
              {QUADRANTS.map((one) => (
                <Line
                  key={one}
                  said={said(one)}
                  many={counts[one] ?? 0}
                  tint={tint(one)}
                  onPick={onQuadrants}
                />
              ))}
              {counts.quadrants ? (
                <Line said={t("noPriority")} many={counts.quadrants} onPick={onQuadrants} />
              ) : null}
            </div>
          ),
        },
      ]}
    />
  );
}

const ROW = "flex min-h-7 w-full items-center gap-2 text-left text-[12.5px]";

function Line({
  said,
  many,
  tint = "text-ink",
  onPick,
}: {
  said: string;
  many: number;
  tint?: string;
  onPick?: () => void;
}) {
  const shown = (
    <>
      <span className="min-w-0 truncate">{said}</span>
      <b className={`ml-auto shrink-0 font-medium tabular-nums ${onPick ? tint : "text-faint"}`}>
        {many}
      </b>
    </>
  );
  if (!onPick) return <p className={`${ROW} text-faint`}>{shown}</p>;
  return (
    <button type="button" onClick={onPick} className={`${ROW} text-soft hover:text-ink`}>
      {shown}
    </button>
  );
}
