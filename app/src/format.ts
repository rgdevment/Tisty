import type { DateSpec, Repeat } from "./core";
import type { Standing } from "./deadlines";
import { type Counted, fill, filled, locale, perCount, t, type Word } from "./locales";

type Formats = {
  day: Intl.DateTimeFormat;
  date: Intl.DateTimeFormat;
  clock: Intl.DateTimeFormat;
  whole: Intl.DateTimeFormat;
  relative: Intl.RelativeTimeFormat;
  percent: Intl.NumberFormat;
};

let cached: (Formats & { for: string }) | null = null;

function formats(): Formats {
  const code = locale();
  if (cached?.for !== code) {
    cached = {
      for: code,
      day: new Intl.DateTimeFormat(code, { weekday: "short", day: "numeric", month: "short" }),
      date: new Intl.DateTimeFormat(code, { day: "numeric", month: "short" }),
      clock: new Intl.DateTimeFormat(code, { hour: "2-digit", minute: "2-digit" }),
      whole: new Intl.DateTimeFormat(code, { dateStyle: "long", timeStyle: "short" }),
      relative: new Intl.RelativeTimeFormat(code, { numeric: "auto" }),
      percent: new Intl.NumberFormat(code, { style: "percent" }),
    };
  }
  return cached;
}

const midnight = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();

// The cloud's day turns at midnight UTC, which is some other hour here, so the hour is said as it falls locally.
export function budgetResets(now = new Date()): string {
  const turns = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate() + 1));
  const clock = formats().clock.format(turns);
  const one = turns.getHours() === 1;
  if (midnight(turns) === midnight(now))
    return fill(one ? "budgetResetsTodayAtOne" : "budgetResetsToday", clock);
  return fill(one ? "budgetResetsTomorrowAtOne" : "budgetResetsTomorrow", clock);
}

// A pause lasts minutes, so only the hour is said, and «a la» goes with one o'clock in Spanish.
export function goesOnAt(at: number, say: (key: Word) => string = t): string {
  const when = new Date(at);
  return filled(
    say(when.getHours() === 1 ? "movePausedAtOne" : "movePaused"),
    formats().clock.format(when),
  );
}

export function stamped(iso: string, now = new Date()): string {
  const at = new Date(iso);
  const time = formats().clock.format(at);
  return daysFrom(iso, now) === 0 ? time : `${formats().day.format(at)} ${time}`;
}

// On paper a date is read later and elsewhere, so it says the whole day, never «today».
export const numbered = (many: number): string => new Intl.NumberFormat(locale()).format(many);

const SHOWN_UP_TO = 99;

export const capped = (many: number): string =>
  many > SHOWN_UP_TO ? `+${SHOWN_UP_TO}` : String(many);

export const pill = (many: number): string =>
  many > SHOWN_UP_TO ? `${SHOWN_UP_TO}+` : String(many);

export const exactly = (many: number): string | undefined =>
  many > SHOWN_UP_TO ? numbered(many) : undefined;

export const wholeStamp = (at: Date): string => formats().whole.format(at);

export const dayOf = (iso: string): string => formats().day.format(new Date(iso));

// A date fixed for every computer, so it is named as the log holds it and not by the hour here.
export const fixedDay = (iso: string): string =>
  new Intl.DateTimeFormat(locale(), {
    day: "numeric",
    month: "long",
    year: "numeric",
    timeZone: "UTC",
  }).format(new Date(iso));

export const todayLong = (now = new Date()): string =>
  new Intl.DateTimeFormat(locale(), {
    weekday: "long",
    day: "numeric",
    month: "long",
  }).format(now);

// «jue 3 dic», «Thu Dec 3»: the short day without the commas Intl puts between its parts.
export const todayShort = (now = new Date()): string =>
  new Intl.DateTimeFormat(locale(), { weekday: "short", day: "numeric", month: "short" })
    .formatToParts(now)
    .map((part) => (part.type === "literal" ? part.value.replace(/,/g, "") : part.value))
    .join("")
    .replace(/\s+/g, " ")
    .trim();

const DAYS_IN_A_MONTH = 30;
const DAYS_IN_A_YEAR = 365;

export function longAgo(seconds: number, now = new Date()): string {
  const days = Math.max(0, Math.floor((now.getTime() - seconds * 1000) / 86_400_000));
  const { relative } = formats();
  if (days >= DAYS_IN_A_YEAR) return relative.format(-Math.floor(days / DAYS_IN_A_YEAR), "year");
  if (days >= DAYS_IN_A_MONTH) return relative.format(-Math.floor(days / DAYS_IN_A_MONTH), "month");
  return relative.format(-days, "day");
}

export const dateOf = (seconds: number): string =>
  new Intl.DateTimeFormat(locale(), { dateStyle: "long" }).format(new Date(seconds * 1000));

export const daysFrom = (iso: string, now = new Date()): number =>
  Math.round((midnight(new Date(iso)) - midnight(now)) / 86_400_000);

export function whenLabel(spec: DateSpec, now = new Date()): string {
  const { day, clock, relative } = formats();
  const at = new Date(spec.at);
  const away = daysFrom(spec.at, now);
  const named = Math.abs(away) <= 1 ? relative.format(away, "day") : day.format(at);
  return spec.has_time ? `${named} ${clock.format(at)}` : named;
}

export function shortStamp(iso: string): string {
  const at = new Date(iso);
  if (Number.isNaN(at.getTime())) return "";
  const { clock, date } = formats();
  return `${date.format(at)} ${clock.format(at)}`;
}

export const clockAt = (iso: string): string => formats().clock.format(new Date(iso));

export function clockOf(spec: DateSpec): string {
  return spec.has_time ? formats().clock.format(new Date(spec.at)) : "";
}

// Once the work has started, the deadline says more than the start.
export const running = (stands?: Standing): boolean =>
  stands === "underway" || stands === "due_soon" || stands === "overdue";

export function dueLabel(spec: DateSpec, now = new Date()): string {
  const away = daysFrom(spec.at, now);
  if (away <= 0) return t("dueToday");
  return away === 1 ? t("dueTomorrow") : fill("dueIn", String(away));
}

export const countedAs = (many: number, key: Counted): string =>
  many === 0 ? "" : perCount(key, many);

export const percentOf = (whole: number): string => formats().percent.format(whole / 100);

export const lateLabel = (spec: DateSpec, now = new Date()): string =>
  fill("lateSince", whenLabel(spec, now));

export function monthOf(iso?: string, now = new Date()): string {
  if (!iso) return "";
  const at = new Date(iso);
  if (Number.isNaN(at.getTime())) return "";

  const here = at.getFullYear() === now.getFullYear();
  return months(here).format(at);
}

let named: { for: string; here: Intl.DateTimeFormat; away: Intl.DateTimeFormat } | null = null;

function months(here: boolean): Intl.DateTimeFormat {
  const code = locale();
  if (named?.for !== code) {
    named = {
      for: code,
      here: new Intl.DateTimeFormat(code, { month: "long" }),
      away: new Intl.DateTimeFormat(code, { month: "long", year: "numeric" }),
    };
  }
  return here ? named.here : named.away;
}

export function cadence(repeat: Repeat): string {
  const { every, unit } = repeat.each;
  const one = every === 1;
  const word = t(
    unit === "day"
      ? one
        ? "aDay"
        : "days"
      : unit === "week"
        ? one
          ? "aWeek"
          : "weeks"
        : unit === "month"
          ? one
            ? "aMonth"
            : "months"
          : one
            ? "aYear"
            : "years",
  );
  const said = one ? fill("everyOne", word) : fill("everyMany", `${every} ${word}`);
  return repeat.until ? `${said} ${fill("untilDay", lastDay(repeat.until))}` : said;
}

function lastDay(iso: string): string {
  const at = new Date(`${iso}T00:00:00`);
  return new Intl.DateTimeFormat(locale(), { day: "numeric", month: "short" }).format(at);
}

export function bandOf(spec: DateSpec | undefined, now = new Date()): string {
  if (!spec) return t("someday");
  const away = daysFrom(spec.at, now);
  if (away === 0) return t("today");
  if (away === 1) return t("tomorrow");
  return formats().day.format(new Date(spec.at));
}

const here = (): string => canonical(Intl.DateTimeFormat().resolvedOptions().timeZone);

const settled = new Map<string, string>();

function canonical(tz: string): string {
  let known = settled.get(tz);
  if (known === undefined) {
    try {
      known = new Intl.DateTimeFormat("en", { timeZone: tz }).resolvedOptions().timeZone;
    } catch {
      known = tz;
    }
    settled.set(tz, known);
  }
  return known;
}

const zones = new Map<string, boolean>();

function usable(tz?: string): tz is string {
  if (!tz) return false;
  const known = zones.get(tz);
  if (known !== undefined) return known;
  try {
    new Intl.DateTimeFormat("en", { timeZone: tz });
    zones.set(tz, true);
    return true;
  } catch {
    zones.set(tz, false);
    return false;
  }
}

const dated = new Map<string, Intl.DateTimeFormat>();

function inZone(tz: string, shape: Intl.DateTimeFormatOptions, tag: string): Intl.DateTimeFormat {
  const key = `${locale()}|${tz}|${tag}`;
  let made = dated.get(key);
  if (!made) {
    made = new Intl.DateTimeFormat(locale(), { ...shape, timeZone: tz });
    dated.set(key, made);
  }
  return made;
}

export function hourIn(iso: string, tz?: string): number | null {
  const at = new Date(iso);
  if (Number.isNaN(at.getTime())) return null;
  if (!tz) return at.getHours();
  const said = inZone(tz, { hour: "2-digit", hour12: false }, "hour").format(at);
  const hour = Number.parseInt(said, 10);
  return Number.isNaN(hour) ? at.getHours() : hour % 24;
}

const days = new Map<string, Intl.DateTimeFormat>();

const dayIn = (at: Date, tz: string): string => {
  let made = days.get(tz);
  if (!made) {
    made = new Intl.DateTimeFormat("en-CA", {
      timeZone: tz,
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
    });
    days.set(tz, made);
  }
  return made.format(at);
};

export function wroteAt(at: string, tz?: string, now = new Date(), reader = here()): string {
  const when = new Date(at);
  if (Number.isNaN(when.getTime())) return "";
  if (!usable(tz)) return stamped(at, now);

  const away = Math.round(
    (Date.parse(`${dayIn(when, tz)}T00:00:00Z`) - Date.parse(`${dayIn(now, tz)}T00:00:00Z`)) /
      86_400_000,
  );
  const named =
    Math.abs(away) <= 1
      ? formats().relative.format(away, "day")
      : inZone(tz, { weekday: "short", day: "numeric", month: "short" }, "day").format(when);
  const clock = inZone(tz, { hour: "2-digit", minute: "2-digit" }, "clock").format(when);

  const same = canonical(tz) === canonical(reader);
  return same ? `${named} ${clock}` : `${named} ${clock} · ${cityOf(tz)}`;
}

const cityOf = (tz: string): string => (tz.split("/").pop() ?? tz).replace(/_/g, " ");

// Every size the window shows is weighed by the same rule, wherever it is asked for.
export { weighed as weigh } from "./previews";
