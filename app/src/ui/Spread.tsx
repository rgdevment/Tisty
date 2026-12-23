import { useEffect, useMemo, useRef, useState } from "react";
import type { List, Task } from "../core";
import { fill, t, type Word } from "../locales";
import {
  capital,
  carriedOf,
  dateSaid,
  dayNumber,
  dayOfTask,
  daysOn,
  freeAfter,
  longName,
  mondayOf,
  monthDays,
  monthsOn,
  moonOf,
  RIVER,
  rangeSaid,
  stamp,
  WEEK,
  waitingOf,
  wholeDay,
} from "../spreadDays";
import { stored } from "../stored";
import { useNoon } from "../today";
import { HEAVY } from "./Ahead";
import Glyph from "./Glyph";
import SpreadAgenda from "./SpreadAgenda";
import type { Hand } from "./SpreadCard";
import SpreadMonth from "./SpreadMonth";
import SpreadTray from "./SpreadTray";
import SpreadWeek from "./SpreadWeek";
import { TRAY, useDealing } from "./useDealing";

interface Props {
  tasks: Task[];
  counts: Record<string, number>;
  lists?: List[];
  beside?: boolean;
  onPlace: (task: string, on: string | null) => void;
  onOpen: (task: Task) => void;
  onCarrying?: (held: boolean) => void;
}

const SETTLES = 4000;
const VIEWS = ["week", "agenda", "month"] as const;
type View = (typeof VIEWS)[number];

const WORDS: Record<View, { name: Word; back: Word; on: Word }> = {
  week: { name: "spreadWeek", back: "spreadWeekBack", on: "spreadWeekOn" },
  agenda: { name: "spreadAgenda", back: "spreadWeekBack", on: "spreadWeekOn" },
  month: { name: "spreadMoon", back: "spreadBack", on: "spreadOn" },
};

const STEPS: Record<string, number | undefined> = {
  ArrowLeft: -1,
  ArrowRight: 1,
  ArrowUp: -WEEK,
  ArrowDown: WEEK,
};

export const spreadView = stored<{ view: View }>("tisty.spread", (said) => ({
  view: VIEWS.find((one) => one === said.view) ?? "week",
}));

const startOf = (view: View, day: string): string =>
  view === "week" ? mondayOf(day) : view === "month" ? monthsOn(day, 0) : day;

const drawnBy = (view: View, day: string): { first: string; last: string } => {
  const from = startOf(view, day);
  if (view === "month") {
    const days = monthDays(from);
    return { first: days[0], last: days[days.length - 1] };
  }
  return { first: from, last: daysOn(from, (view === "week" ? WEEK : RIVER) - 1) };
};

const kept = (task: Task, on: string): string =>
  task.date?.has_time ? `${on}${task.date.at.slice(10)}` : on;

const named = (key: string): string => `${longName(key)} ${dayNumber(key)}`;

export default function Spread({
  tasks,
  counts,
  lists = [],
  beside,
  onPlace,
  onOpen,
  onCarrying,
}: Props) {
  const today = stamp(useNoon());
  const [view, setView] = useState<View>(() => spreadView.current().view);
  const [anchor, setAnchor] = useState<string | null>(null);
  const [asked, setAsked] = useState<{
    task: string;
    on: string;
    many: number;
    free?: string;
  } | null>(null);
  const [moved, setMoved] = useState<{ task: string; on: string | null } | null>(null);
  const [said, setSaid] = useState("");
  const awaited = useRef<{
    task: string;
    on: string | null;
    passing: (string | null)[];
    follow: boolean;
    until: number;
  } | null>(null);
  const root = useRef<HTMLElement>(null);

  const carried = useMemo(() => carriedOf(tasks), [tasks]);
  const waiting = useMemo(() => waitingOf(tasks), [tasks]);
  const from = startOf(view, anchor ?? today);

  const reach = (day: string, by: View = view) =>
    setAnchor(startOf(by, day) === startOf(by, today) ? null : day);

  const look = (next: View) => {
    setView(next);
    if (anchor) reach(anchor, next);
  };

  const goingTo = (task: string) => {
    const one = awaited.current;
    return one?.task === task && Date.now() < one.until ? one : null;
  };

  const place = (task: Task, on: string | null, follow: boolean) => {
    const ahead = goingTo(task.id);
    const passing = ahead ? [...ahead.passing, ahead.on] : [dayOfTask(task) ?? null];
    awaited.current = { task: task.id, on, passing, follow, until: Date.now() + SETTLES };
    onPlace(task.id, on && kept(task, on));
  };

  const land = (task: Task, on: string, follow = false) => {
    place(task, on, follow);
    const many = (carried.get(on)?.filter((one) => one.id !== task.id).length ?? 0) + 1;
    setAsked(
      many < HEAVY ? null : { task: task.id, on, many, free: freeAfter(carried, on, today) },
    );
  };

  const lift = (task: Task, follow = false) => {
    if (!task.date) return;
    place(task, null, follow);
    setAsked(null);
  };

  const { held, over, ghost, carry } = useDealing({
    root,
    onOpen,
    onCarrying,
    onDrop: (id, where) => {
      const task = tasks.find((one) => one.id === id);
      if (!task) return;
      if (where === TRAY) lift(task);
      else if (where !== dayOfTask(task)) land(task, where);
    },
  });

  const walked = (e: React.KeyboardEvent, task: Task, on?: string) => {
    if (!e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
    const by = STEPS[e.key];
    const off = e.key === "Delete" || e.key === "Backspace";
    if (!off && by === undefined) return;
    e.preventDefault();
    e.stopPropagation();
    if (off) return lift(task, true);
    const { first, last } = drawnBy(view, from);
    const dealt = first <= today && today <= last ? today : from;
    const bound = goingTo(task.id);
    const day = bound ? bound.on : (dayOfTask(task) ?? on);
    land(task, day ? daysOn(day, by ?? 0) : dealt, true);
  };

  const hand: Hand = {
    held,
    over,
    grip: (task, on) => ({ ...carry(task), onKeyDown: (e) => walked(e, task, on) }),
  };

  // Said, and followed, only once the task comes back with its new day: a refused move is not news.
  // biome-ignore lint/correctness/useExhaustiveDependencies: only what came back settles a move
  useEffect(() => {
    const one = awaited.current;
    if (!one) return;
    const task = tasks.find((it) => it.id === one.task);
    const day = task && (dayOfTask(task) ?? null);
    const late = Date.now() >= one.until;
    if (day !== undefined && day !== one.on && one.passing.includes(day) && !late) return;
    awaited.current = null;
    if (!task || day !== one.on || late) return;
    setSaid(
      one.on
        ? fill("spreadMoved", task.title, wholeDay(one.on))
        : fill("spreadMovedOff", task.title),
    );
    if (!one.follow) return;
    const { first, last } = drawnBy(view, from);
    if (one.on && (one.on < first || one.on > last)) reach(one.on);
    setMoved({ task: one.task, on: one.on });
  }, [tasks]);

  useEffect(() => {
    if (!moved) return;
    const spot = moved.on ? `[data-day="${moved.on}"]` : "[data-tray]";
    const card = `[data-task="${moved.task}"]`;
    const find = (one: string) => root.current?.querySelector<HTMLElement>(one);
    (find(`${spot} ${card}`) ?? find(card))?.focus();
  }, [moved]);

  const carrying = held ? tasks.find((one) => one.id === held) : undefined;
  const range =
    view === "month"
      ? moonOf(from)
      : view === "week"
        ? rangeSaid(from, daysOn(from, WEEK - 1), today)
        : from === today
          ? t("spreadFromToday")
          : fill("spreadSince", dateSaid(from, today));

  const tray = (column = false) => (
    <SpreadTray
      waiting={waiting}
      many={counts.tray ?? waiting.length}
      hand={hand}
      losing={carrying?.date !== undefined}
      column={column}
    />
  );

  return (
    <section
      ref={root}
      className={`flex min-h-0 flex-1 flex-col gap-3 px-5 pb-4 ${held ? "cursor-grabbing select-none" : ""} ${
        beside ? "@min-[1264px]:pr-[404px]" : ""
      }`}
    >
      <div data-tauri-drag-region className="h-9 shrink-0" />
      <header
        className={`-mt-3 flex shrink-0 items-center gap-3 ${beside ? "@max-[1264px]:pr-[384px]" : ""}`}
      >
        <h2 className="text-[27px] leading-tight font-semibold -tracking-[0.02em]">
          {t("spread")}
        </h2>
        <p
          aria-live="polite"
          className={`min-w-0 truncate pt-1 text-[13px] text-soft ${beside ? "@max-[1264px]:sr-only" : ""}`}
        >
          {range}
        </p>
        <div className="ml-auto flex shrink-0 items-center gap-0.5">
          <Turn
            label={t(WORDS[view].back)}
            onTurn={() => reach(view === "month" ? monthsOn(from, -1) : daysOn(from, -WEEK))}
            className="rotate-90"
          />
          <button
            type="button"
            onClick={() => {
              setAnchor(null);
              const row = root.current?.querySelector(`[data-day="${today}"]`);
              row?.scrollIntoView?.({ block: "start" });
            }}
            className="rounded-md px-2 py-1 text-[12.5px] text-soft hover:bg-hover hover:text-ink"
          >
            {t("spreadNow")}
          </button>
          <Turn
            label={t(WORDS[view].on)}
            onTurn={() => reach(view === "month" ? monthsOn(from, 1) : daysOn(from, WEEK))}
            className="-rotate-90"
          />
        </div>
        <fieldset className="flex shrink-0 gap-0.5 rounded-[10px] bg-hover p-0.5">
          <legend className="sr-only">{t("spreadViews")}</legend>
          {VIEWS.map((one) => (
            <button
              key={one}
              type="button"
              aria-pressed={view === one}
              onClick={() => {
                spreadView.put({ view: one });
                look(one);
              }}
              className={`min-w-18 rounded-md px-2.5 py-1 text-[12.5px] transition-colors duration-150 ${
                view === one
                  ? "bg-sheet font-semibold ring-1 ring-hair"
                  : "text-soft hover:text-ink"
              }`}
            >
              {t(WORDS[one].name)}
            </button>
          ))}
        </fieldset>
      </header>

      {view === "agenda" ? (
        <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_280px] gap-6">
          <SpreadAgenda
            key={from}
            from={from}
            today={today}
            carried={carried}
            lists={lists}
            hand={hand}
          />
          {tray(true)}
        </div>
      ) : (
        <>
          {tray()}
          {view === "week" ? (
            <SpreadWeek
              from={from}
              today={today}
              carried={carried}
              hand={hand}
              onReach={(day) => reach(day)}
            />
          ) : (
            <SpreadMonth
              from={from}
              today={today}
              carried={carried}
              hand={hand}
              moved={moved?.task}
              onReach={(day) => {
                setView("week");
                reach(day, "week");
              }}
            />
          )}
        </>
      )}

      {asked && (
        <p className="flex shrink-0 flex-wrap items-baseline gap-x-2 gap-y-1 border-l-2 border-hue-amber py-1 pl-2.5 text-[12.5px] leading-snug text-soft">
          <span className="text-ink">
            {capital(fill("spreadCrowded", named(asked.on), String(asked.many)))}
          </span>
          {asked.free && (
            <>
              <span>{capital(fill("spreadRoom", named(asked.free)))}</span>
              <button
                type="button"
                onClick={() => {
                  const task = tasks.find((one) => one.id === asked.task);
                  if (task && asked.free) place(task, asked.free, true);
                  setAsked(null);
                }}
                className="text-accent hover:underline"
              >
                {fill("spreadMoveIt", named(asked.free))}
              </button>
            </>
          )}
          <button
            type="button"
            onClick={() => setAsked(null)}
            className="text-faint hover:text-ink"
          >
            {t("spreadLeaveIt")}
          </button>
        </p>
      )}

      <p role="status" aria-live="polite" className="sr-only">
        {said}
      </p>

      {carrying && (
        <div
          ref={ghost}
          aria-hidden="true"
          className="shadow-lift-tall pointer-events-none fixed top-0 left-0 z-50 max-w-[240px] truncate rounded-md border border-accent bg-bg px-2 py-1 text-[12.5px]"
        >
          {carrying.title}
        </div>
      )}
    </section>
  );
}

interface TurnProps {
  label: string;
  className: string;
  onTurn: () => void;
}

function Turn({ label, className, onTurn }: TurnProps) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onTurn}
      className="grid size-7 place-items-center rounded-md text-faint hover:bg-hover hover:text-ink"
    >
      <Glyph name="chevron" className={`h-3.5 w-3.5 ${className}`} />
    </button>
  );
}
