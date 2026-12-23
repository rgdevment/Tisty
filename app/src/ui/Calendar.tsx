import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { locale, t } from "../locales";

interface Props {
  value?: string;
  inline?: boolean;
  onPick: (iso: string) => void;
  onClear: () => void;
  onClose: () => void;
}

export default function Calendar({ value, inline, onPick, onClear, onClose }: Props) {
  const box = useRef<HTMLDivElement>(null);
  const today = civil(new Date());
  const [month, setMonth] = useState(() => first(value ?? today));
  const [cursor, setCursor] = useState<string | null>(null);
  const [held, setHeld] = useState(value);
  const standing = useRef<HTMLButtonElement>(null);
  const walked = useRef(false);

  if (held !== value) {
    setHeld(value);
    setCursor(value ?? null);
  }

  useLayoutEffect(() => {
    if (!walked.current) return;
    walked.current = false;
    standing.current?.focus();
  });

  useEffect(() => {
    const away = (e: MouseEvent) => {
      if (!box.current?.contains(e.target as Node)) onClose();
    };
    // Ahead of the dialog around it, so Escape closes only the calendar.
    const key = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      onClose();
    };
    if (!inline) document.addEventListener("mousedown", away);
    document.addEventListener("keydown", key, true);
    return () => {
      document.removeEventListener("mousedown", away);
      document.removeEventListener("keydown", key, true);
    };
  }, [inline, onClose]);

  const { day: named, heading, whole } = formats();
  const weeks = weeksOf(month);
  const stop = stopIn(month, weeks.flat(), cursor, [value, today]);

  const turn = (to: Date) => {
    setCursor(null);
    setMonth(to);
  };

  const walk = (event: React.KeyboardEvent) => {
    if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
    const to = STEPS[event.key]?.(dayOn(stop));
    if (!to) return;
    event.preventDefault();
    event.stopPropagation();
    walked.current = true;
    setCursor(civil(to));
    setMonth(new Date(to.getFullYear(), to.getMonth(), 1));
  };

  return (
    <div
      ref={box}
      className={
        inline
          ? "w-full text-[12.5px]"
          : "absolute top-6 left-0 z-10 w-[236px] rounded-[10px] border border-line bg-bg p-2.5 text-[12.5px] shadow-lift"
      }
    >
      <div className="mb-1.5 flex items-center">
        <Step to={-1} on={month} go={turn} />
        <span className="flex-1 text-center font-medium text-ink first-letter:uppercase">
          {heading.format(month)}
        </span>
        <Step to={1} on={month} go={turn} />
      </div>

      <div className="grid grid-cols-7 text-center text-[10.5px] text-faint">
        {week().map((day) => (
          <span key={day.getTime()} className="py-1">
            {named.format(day).slice(0, 2)}
          </span>
        ))}
      </div>

      <div role="grid" aria-label={heading.format(month)} onKeyDown={walk} className="grid gap-px">
        {weeks.map((week) => (
          <div key={civil(week[0])} role="row" tabIndex={-1} className="grid grid-cols-7 gap-px">
            {week.map((day) => {
              const iso = civil(day);
              const dressed =
                iso === value
                  ? "bg-accent font-medium text-bg"
                  : iso === today
                    ? "font-semibold text-accent hover:bg-hover"
                    : `hover:bg-hover ${day.getMonth() === month.getMonth() ? "text-ink" : "text-faint"}`;
              return (
                <div
                  key={iso}
                  role="gridcell"
                  tabIndex={-1}
                  aria-selected={iso === value}
                  className="grid"
                >
                  <button
                    ref={iso === stop ? standing : undefined}
                    type="button"
                    tabIndex={iso === stop ? 0 : -1}
                    aria-label={whole.format(day)}
                    aria-current={iso === today ? "date" : undefined}
                    onFocus={() => setCursor(iso)}
                    onClick={() => onPick(iso)}
                    className={`h-[26px] rounded-md tabular-nums ${dressed}`}
                  >
                    {day.getDate()}
                  </button>
                </div>
              );
            })}
          </div>
        ))}
      </div>

      <div className="mt-1.5 flex gap-1.5 border-t border-hair pt-2">
        {[
          [t("today"), 0],
          [t("tomorrow"), 1],
        ].map(([label, away]) => (
          <button
            key={label}
            type="button"
            onClick={() => onPick(civil(shifted(away as number)))}
            className="flex-1 rounded-md bg-hover py-1 hover:bg-active"
          >
            {label}
          </button>
        ))}
        <button
          type="button"
          onClick={onClear}
          className="flex-1 rounded-md bg-hover py-1 text-soft hover:bg-active"
        >
          {t("remove")}
        </button>
      </div>
    </div>
  );
}

function Step({ to, on, go }: { to: number; on: Date; go: (d: Date) => void }) {
  return (
    <button
      type="button"
      aria-label={t(to < 0 ? "prevMonth" : "nextMonth")}
      onClick={() => go(new Date(on.getFullYear(), on.getMonth() + to, 1))}
      className="flex h-6 w-6 items-center justify-center rounded-md text-faint hover:bg-hover hover:text-ink"
    >
      {to < 0 ? "‹" : "›"}
    </button>
  );
}

let cached: {
  for: string;
  day: Intl.DateTimeFormat;
  heading: Intl.DateTimeFormat;
  whole: Intl.DateTimeFormat;
} | null = null;

function formats() {
  const code = locale();
  if (cached?.for !== code) {
    cached = {
      for: code,
      day: new Intl.DateTimeFormat(code, { weekday: "short" }),
      heading: new Intl.DateTimeFormat(code, { month: "long", year: "numeric" }),
      whole: new Intl.DateTimeFormat(code, { dateStyle: "full" }),
    };
  }
  return cached;
}

function opens(): number {
  const info = new Intl.Locale(locale()) as Intl.Locale & { weekInfo?: { firstDay: number } };
  return (info.weekInfo?.firstDay ?? 1) % 7;
}

const first = (iso: string): Date => {
  const [y, m] = iso.split("-").map(Number);
  const at = new Date(y, m - 1, 1);
  if (!Number.isNaN(at.getTime())) return at;
  const now = new Date();
  return new Date(now.getFullYear(), now.getMonth(), 1);
};

const shifted = (days: number): Date => {
  const on = new Date();
  on.setDate(on.getDate() + days);
  return on;
};

function civil(on: Date): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${on.getFullYear()}-${pad(on.getMonth() + 1)}-${pad(on.getDate())}`;
}

function week(): Date[] {
  const from = new Date(2024, 0, 7 + opens());
  return Array.from({ length: 7 }, (_, i) => new Date(2024, 0, from.getDate() + i));
}

function weeksOf(month: Date): Date[][] {
  const from = moved(month, -column(month));
  return Array.from({ length: 6 }, (_, week) =>
    Array.from({ length: 7 }, (_, day) => moved(from, week * 7 + day)),
  );
}

const column = (on: Date): number => (on.getDay() - opens() + 7) % 7;

const moved = (on: Date, days: number): Date =>
  new Date(on.getFullYear(), on.getMonth(), on.getDate() + days);

function monthsOn(on: Date, months: number): Date {
  const last = new Date(on.getFullYear(), on.getMonth() + months + 1, 0);
  return new Date(last.getFullYear(), last.getMonth(), Math.min(on.getDate(), last.getDate()));
}

const STEPS: Record<string, ((on: Date) => Date) | undefined> = {
  ArrowLeft: (on) => moved(on, -1),
  ArrowRight: (on) => moved(on, 1),
  ArrowUp: (on) => moved(on, -7),
  ArrowDown: (on) => moved(on, 7),
  Home: (on) => moved(on, -column(on)),
  End: (on) => moved(on, 6 - column(on)),
  PageUp: (on) => monthsOn(on, -1),
  PageDown: (on) => monthsOn(on, 1),
};

const dayOn = (iso: string): Date => {
  const [y, m, d] = iso.split("-").map(Number);
  return new Date(y, m - 1, d);
};

function stopIn(
  month: Date,
  shown: Date[],
  cursor: string | null,
  wanted: (string | undefined)[],
): string {
  if (cursor && shown.some((day) => civil(day) === cursor)) return cursor;
  const own = shown.filter((day) => day.getMonth() === month.getMonth()).map(civil);
  return wanted.find((iso) => iso && own.includes(iso)) ?? own[0];
}
