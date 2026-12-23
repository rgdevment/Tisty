import type { CSSProperties } from "react";
import { perCount, t } from "../locales";
import {
  type Carried,
  capital,
  datedBefore,
  datedIn,
  dayNumber,
  daysOn,
  mondayOf,
  oncePerTask,
  rangeSaid,
  resting,
  shortName,
  WEEK,
  walk,
  wholeDay,
} from "../spreadDays";
import SpreadCard, { DayDrops, type Hand, Load, lit } from "./SpreadCard";

const NEXT_SHOWN = 2;

interface Props {
  from: string;
  today: string;
  carried: Carried;
  hand: Hand;
  onReach: (day: string) => void;
}

export default function SpreadWeek({ from, today, carried, hand, onReach }: Props) {
  const days = walk(from, WEEK);
  const columns = days
    .map((key) => `minmax(0, ${resting(key) && !carried.get(key)?.length ? 0.7 : 1}fr)`)
    .join(" ");
  const next = walk(daysOn(from, WEEK), WEEK);
  const coming = oncePerTask(datedIn(carried, next));
  const before = from <= today ? datedBefore(carried, from) : [];
  const upcoming = daysOn(mondayOf(today), WEEK) === next[0];

  return (
    <div className="@container/week flex min-h-0 flex-1 flex-col gap-3">
      <ol
        className="grid min-h-0 flex-1 grid-cols-(--days) gap-2 @max-[1040px]/week:grid-cols-6 @max-[1040px]/week:grid-rows-2"
        style={{ "--days": columns } as CSSProperties}
      >
        {days.map((key) => {
          const mine = carried.get(key) ?? [];
          const now = key === today;
          return (
            <li
              key={key}
              data-day={key}
              aria-current={now ? "date" : undefined}
              className={`flex min-h-0 min-w-0 flex-col gap-2 rounded-[10px] p-1.5 pt-2 transition-colors ${
                resting(key) ? "" : "@max-[1040px]/week:row-span-2"
              } ${hand.over === key ? lit(true) : now ? "bg-accent-soft" : "bg-hover"}`}
            >
              <h3 className="flex items-baseline gap-1.5 px-1">
                <span className="sr-only">{wholeDay(key)}</span>
                <span
                  aria-hidden="true"
                  className={`text-[21px] leading-tight font-semibold tabular-nums ${
                    now ? "text-accent" : key < today ? "text-faint" : ""
                  }`}
                >
                  {dayNumber(key)}
                </span>
                <span
                  aria-hidden="true"
                  className={`text-[12.5px] ${now ? "text-accent" : "text-faint"}`}
                >
                  {shortName(key)}
                </span>
                <span className="ml-auto">
                  {mine.length ? (
                    <Load many={mine.length} now={now} />
                  ) : (
                    <span className="sr-only">{t("spreadFree")}</span>
                  )}
                </span>
              </h3>
              {mine.length > 0 && (
                <ul className="scroller -m-0.5 flex min-h-0 flex-1 flex-col gap-1.5 p-0.5">
                  {mine.map((task) => (
                    <li key={task.id}>
                      <SpreadCard task={task} hand={hand} look="card" on={key} />
                    </li>
                  ))}
                </ul>
              )}
            </li>
          );
        })}
      </ol>

      <div className="flex min-h-8 shrink-0 items-center gap-3 px-1 text-[12.5px]">
        <h3 className="shrink-0 font-semibold">
          {upcoming ? t("spreadNext") : rangeSaid(next[0], next[WEEK - 1], today)}
        </h3>
        {hand.held && <DayDrops days={next} hand={hand} />}
        <ul className={hand.held ? "hidden" : "flex min-w-0 flex-1 items-center gap-3"}>
          {coming.slice(0, NEXT_SHOWN).map(({ on, task }) => (
            <li key={`${on} ${task.id}`} className="flex min-w-0 items-center">
              <span className="shrink-0 text-faint tabular-nums">
                {shortName(on)} {dayNumber(on)}
              </span>
              <SpreadCard task={task} hand={hand} look="line" on={on} />
            </li>
          ))}
          {coming.length === 0 && <li className="text-faint">{capital(t("spreadFree"))}</li>}
          {coming.length > NEXT_SHOWN && (
            <li className="shrink-0">
              <button
                type="button"
                onClick={() => onReach(next[0])}
                className="rounded-md px-2 py-1 text-accent hover:bg-hover"
              >
                {perCount("spreadMore", coming.length - NEXT_SHOWN)}
              </button>
            </li>
          )}
        </ul>
        {before.length > 0 && (
          <button
            type="button"
            onClick={() => onReach(before[before.length - 1].on)}
            className="shrink-0 rounded-md px-2 py-1 text-hue-amber hover:bg-hover"
          >
            {perCount("spreadEarlier", before.length)}
          </button>
        )}
      </div>
    </div>
  );
}
