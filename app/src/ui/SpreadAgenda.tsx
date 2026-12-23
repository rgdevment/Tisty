import { type ReactNode, useState } from "react";
import type { List } from "../core";
import { fill, perCount, t } from "../locales";
import {
  agendaOf,
  type Carried,
  capital,
  type Dated,
  datedBefore,
  datedIn,
  dateSaid,
  dayNumber,
  daysOn,
  longName,
  nextDayName,
  sameMonth,
  shortName,
} from "../spreadDays";
import Glyph from "./Glyph";
import SpreadCard, { DayDrops, type Hand, Load, lit } from "./SpreadCard";

const DROPS = 28;

interface Props {
  from: string;
  today: string;
  carried: Carried;
  lists: List[];
  hand: Hand;
}

const near = (key: string, today: string): string =>
  `${longName(key)} ${sameMonth(key, today) ? dayNumber(key) : dateSaid(key, today)}`;

export default function SpreadAgenda({ from, today, carried, lists, hand }: Props) {
  const [opened, setOpened] = useState(false);
  const stretches = agendaOf(carried, from, today);
  const before = from <= today ? datedBefore(carried, from) : [];
  const listed = new Map(lists.map((one) => [one.id, one.name]));

  const lines = (all: Dated[], dated = false) => (
    <ul className="flex min-w-0 flex-col">
      {all.map(({ on, task }) => (
        <li key={`${on} ${task.id}`} className="flex min-w-0 items-center">
          {dated && (
            <span className="w-24 shrink-0 pl-2 text-[11.5px] text-faint tabular-nums">
              {shortName(on)} {dateSaid(on, today)}
            </span>
          )}
          <SpreadCard
            task={task}
            hand={hand}
            look="line"
            on={on}
            beside={task.list ? listed.get(task.list) : undefined}
          />
        </li>
      ))}
    </ul>
  );

  const headed = (key: string): [string, string] => {
    if (key === today) return [t("spreadNow"), near(key, today)];
    if (key === daysOn(today, 1)) return [nextDayName(), near(key, today)];
    return [capital(longName(key)), dateSaid(key, today)];
  };

  return (
    <div className="scroller -ml-2 min-h-0 pr-1">
      {before.length > 0 && (
        <Row
          head={<h3 className="text-[13px] font-semibold text-hue-amber">{t("spreadBefore")}</h3>}
        >
          <button
            type="button"
            aria-expanded={opened}
            onClick={() => setOpened(!opened)}
            className="flex items-center gap-1.5 rounded-md px-2 py-1 text-[12.5px] text-soft hover:bg-hover hover:text-ink"
          >
            <Glyph name="chevron" className={`h-3 w-3 ${opened ? "" : "-rotate-90"}`} />
            {perCount("spreadEarlier", before.length)}
          </button>
          {opened && lines(before, true)}
        </Row>
      )}
      <ol>
        {stretches.map(({ days, free }, at) => {
          const [first] = days;
          const last = days[days.length - 1];
          if (free && days.length > 1) {
            const ends = at === stretches.length - 1;
            return (
              <Row
                key={first}
                item
                head={
                  <p className="text-[12.5px] text-faint">
                    {capital(
                      ends
                        ? fill("spreadSince", near(first, today))
                        : fill("spreadThrough", near(first, today), near(last, today)),
                    )}
                  </p>
                }
              >
                {hand.held ? (
                  <div className="px-2">
                    <DayDrops days={ends ? days.slice(0, DROPS) : days} hand={hand} />
                  </div>
                ) : (
                  <p className="px-2 py-1 text-[12.5px] text-faint">{capital(t("spreadFree"))}</p>
                )}
              </Row>
            );
          }
          const mine = datedIn(carried, [first]);
          const [name, date] = headed(first);
          return (
            <Row
              key={first}
              item
              day={first}
              now={first === today}
              over={hand.over === first}
              head={
                <h3>
                  <span
                    className={`flex items-baseline gap-1.5 text-[13px] font-semibold ${
                      first === today ? "text-accent" : ""
                    }`}
                  >
                    {name} <Load many={mine.length} now={first === today} heavy />
                  </span>
                  <span className="block text-[11.5px] text-faint">{date}</span>
                </h3>
              }
            >
              {mine.length ? (
                lines(mine)
              ) : (
                <p className="px-2 py-1 text-[12.5px] text-faint">{capital(t("spreadFree"))}</p>
              )}
            </Row>
          );
        })}
      </ol>
    </div>
  );
}

interface RowProps {
  head: ReactNode;
  children: ReactNode;
  item?: boolean;
  day?: string;
  now?: boolean;
  over?: boolean;
}

function Row({ head, children, item, day, now, over }: RowProps) {
  const Box = item ? "li" : "section";
  return (
    <Box
      data-day={day}
      aria-current={now ? "date" : undefined}
      className={`relative grid grid-cols-[184px_minmax(0,1fr)] gap-x-2 py-2.5 transition-colors after:absolute after:inset-x-2 after:bottom-0 after:h-px after:bg-hair last:after:hidden ${
        over ? `rounded-[10px] ${lit(true)}` : ""
      }`}
    >
      <div className="px-2 pt-1">{head}</div>
      <div className="min-w-0">{children}</div>
    </Box>
  );
}
