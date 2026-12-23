import type { Coming, DateSpec, Habit } from "../core";
import { cadence, clockOf } from "../format";
import { locale, t } from "../locales";
import { useMinute } from "../today";
import { laid, paint } from "./Routine";

interface Props {
  coming: Coming[];
  routines: Habit[];
  days: number;
  onOpen: (task: string) => void;
}

export const HEAVY = 3;
export const WEEK = 7;
const BEADS = 5;

export interface Day {
  at: Date;
  key: string;
  held: Coming[];
}

type Telling = Record<"weekday" | "named" | "span", Intl.DateTimeFormat>;

let cached: ({ for: string } & Telling) | undefined;

const telling = (): Telling => {
  const code = locale();
  if (cached?.for !== code) {
    cached = {
      for: code,
      weekday: new Intl.DateTimeFormat(code, { weekday: "short" }),
      named: new Intl.DateTimeFormat(code, { weekday: "long" }),
      span: new Intl.DateTimeFormat(code, { weekday: "long", day: "numeric" }),
    };
  }
  return cached;
};

export const weekday = (): Intl.DateTimeFormat => telling().weekday;

const dayOf = (iso: string): string => {
  const at = new Date(`${iso}T12:00:00`);
  return Number.isNaN(at.getTime()) ? iso : `${weekday().format(at)} ${at.getDate()}`;
};

const stamp = (at: Date): string =>
  `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, "0")}-${String(at.getDate()).padStart(2, "0")}`;

const stretch = (days: number, now: Date): Date[] => {
  const out: Date[] = [];
  for (let i = 1; i <= days; i += 1) {
    out.push(new Date(now.getFullYear(), now.getMonth(), now.getDate() + i));
  }
  return out;
};

export const specOf = (one: Coming): DateSpec | undefined =>
  one.due ? one.task.deadline : one.task.date;

const sorted = (all: Coming[]): Coming[] =>
  [...all].sort((a, b) => {
    const one = specOf(a)?.has_time ? (specOf(a)?.at ?? "") : "";
    const two = specOf(b)?.has_time ? (specOf(b)?.at ?? "") : "";
    if (one && two) return one.localeCompare(two);
    if (one) return -1;
    if (two) return 1;
    return 0;
  });

export const spreadOf = (coming: Coming[], days: number, now: Date): Day[] =>
  stretch(days, now).map((at) => {
    const key = stamp(at);
    return { at, key, held: sorted(coming.filter((one) => one.on === key)) };
  });

type Run = { free: boolean; days: Day[] };

// Free days that follow one another are told in one line, and a day holding something has its own.
const runsOf = (spread: Day[]): Run[] =>
  spread.reduce<Run[]>((runs, day) => {
    const free = day.held.length === 0;
    const last = runs[runs.length - 1];
    if (free && last?.free) last.days.push(day);
    else runs.push({ free, days: [day] });
    return runs;
  }, []);

const freeSaid = (days: Day[]): string => {
  const { span } = telling();
  const [first, last] = [days[0].at, days[days.length - 1].at];
  return days.length > 1 ? `${span.format(first)} – ${span.format(last)}` : span.format(first);
};

export default function Ahead({ coming, routines, days, onOpen }: Props) {
  const minute = useMinute();
  const spread = spreadOf(coming, days, minute);
  const kept = routines.filter((one) => one.task.repeat);

  const strip =
    kept.length > 0 ? (
      <div className="flex flex-col gap-1 border-b border-hair pb-2.5">
        {kept.map((one) => (
          <button
            key={one.task.id}
            type="button"
            onClick={() => onOpen(one.task.id)}
            className="flex items-center gap-1.5 text-left text-[12.5px] leading-snug text-soft hover:text-ink"
          >
            <span className="shrink-0 text-[10.5px] text-faint">
              {one.task.repeat ? cadence(one.task.repeat) : ""}
              {one.on ? ` · ${dayOf(one.on)}` : ""}
            </span>
            <span className="min-w-0 truncate">{one.task.title}</span>
            {one.series && (
              <span className="ml-auto flex shrink-0 items-center gap-1.5">
                <span className="flex gap-px" aria-hidden="true">
                  {laid(one.series, BEADS)
                    .slice(-BEADS)
                    .map((day) => (
                      <span key={day.key} className={`h-1.5 w-1.5 rounded-md ${paint(day.mark)}`} />
                    ))}
                </span>
                <span className="tabular-nums text-ink">{one.series.streak}</span>
              </span>
            )}
          </button>
        ))}
      </div>
    ) : null;

  if (spread.every((day) => day.held.length === 0) && kept.length === 0) {
    return <p className="py-px text-[12.5px] leading-snug text-faint">{t("aheadNothing")}</p>;
  }

  return (
    <div className="flex flex-col gap-3">
      {strip}
      {runsOf(spread).map((run) =>
        run.free ? (
          <p
            key={run.days[0].key}
            className="text-[12.5px] leading-snug text-faint first-letter:uppercase"
          >
            {freeSaid(run.days)} · {t("aheadFree")}
          </p>
        ) : (
          <Held
            key={run.days[0].key}
            day={run.days[0]}
            next={run.days[0] === spread[0]}
            onOpen={onOpen}
          />
        ),
      )}
    </div>
  );
}

function Held({ day, next, onOpen }: { day: Day; next: boolean; onOpen: Props["onOpen"] }) {
  const heavy = day.held.length >= HEAVY;
  const named = telling().named.format(day.at);
  return (
    <div>
      <p className="mb-0.5 flex items-baseline gap-1.5 text-[12.5px] text-faint">
        <b className="font-semibold text-ink first-letter:uppercase">
          {next ? t("tomorrow") : named}
        </b>
        {next && <span>{named}</span>}
        <span className={`tabular-nums ${heavy ? "font-semibold text-hue-amber" : ""}`}>
          {day.at.getDate()}
        </span>
      </p>
      {day.held.map((one) => {
        const spec = specOf(one);
        return (
          <button
            key={`${one.task.id} ${one.on}`}
            type="button"
            onClick={() => onOpen(one.task.id)}
            className={`flex w-full items-baseline gap-1.5 py-[3px] text-left text-[12.5px] leading-snug hover:text-ink ${
              one.due ? "text-hue-amber" : "text-soft"
            }`}
          >
            {spec?.has_time && (
              <span className="shrink-0 tabular-nums text-faint">{clockOf(spec)}</span>
            )}
            <span className="min-w-0 truncate">{one.task.title}</span>
          </button>
        );
      })}
    </div>
  );
}
