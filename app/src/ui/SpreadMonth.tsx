import type { Task } from "../core";
import {
  type Carried,
  CELLS,
  dayNumber,
  mondayOf,
  resting,
  sameMonth,
  shortName,
  WEEK,
  walk,
  wholeDay,
} from "../spreadDays";
import SpreadCard, { type Hand, Load, lit } from "./SpreadCard";

const GLANCE = 3;

interface Props {
  from: string;
  today: string;
  carried: Carried;
  hand: Hand;
  /// A task just moved with the keyboard, drawn even where its day is full, so the focus finds it.
  moved?: string;
  onReach: (day: string) => void;
}

const glanced = (mine: Task[], moved?: string): Task[] => {
  const seen = mine.slice(0, GLANCE);
  const late = mine.slice(GLANCE).find((one) => one.id === moved);
  return late ? [...seen.slice(0, -1), late] : seen;
};

export default function SpreadMonth({ from, today, carried, hand, moved, onReach }: Props) {
  const days = walk(mondayOf(from), CELLS);
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-1.5">
      <div aria-hidden="true" className="grid grid-cols-7 gap-1.5">
        {days.slice(0, WEEK).map((key) => (
          <span key={key} className="pl-2 text-[11.5px] text-faint">
            {shortName(key)}
          </span>
        ))}
      </div>
      <ol className="grid min-h-0 flex-1 auto-rows-fr grid-cols-7 gap-1.5">
        {days.map((key) => {
          const mine = carried.get(key) ?? [];
          const now = key === today;
          const away = !sameMonth(key, from);
          return (
            <li
              key={key}
              data-day={key}
              aria-current={now ? "date" : undefined}
              aria-label={[wholeDay(key), ...mine.map((one) => one.title)].join(", ")}
              className={`relative flex min-h-0 min-w-0 flex-col gap-px overflow-hidden rounded-[10px] border p-1 transition-colors hover:border-line ${
                hand.over === key
                  ? `border-transparent ${lit(true)}`
                  : now
                    ? "border-transparent bg-accent-soft"
                    : away
                      ? "border-hair border-dashed"
                      : resting(key)
                        ? "border-transparent bg-hover"
                        : "border-hair bg-sheet"
              }`}
            >
              <span className="flex items-baseline justify-between px-1">
                <button
                  type="button"
                  aria-label={wholeDay(key)}
                  onClick={() => onReach(key)}
                  className={`text-[12.5px] tabular-nums after:absolute after:inset-0 after:rounded-[10px] ${
                    now ? "font-semibold text-accent" : away ? "text-faint" : "text-ink"
                  }`}
                >
                  {dayNumber(key)}
                </button>
                <Load many={mine.length} />
              </span>
              {glanced(mine, moved).map((task) => (
                <span key={task.id} className="relative flex min-w-0 shrink-0">
                  <SpreadCard task={task} hand={hand} look="small" on={key} />
                </span>
              ))}
              {mine.length > GLANCE && (
                <span className="px-1 text-[10.5px] text-faint tabular-nums">
                  +{mine.length - GLANCE}
                </span>
              )}
            </li>
          );
        })}
      </ol>
    </div>
  );
}
