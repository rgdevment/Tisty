import type { Speech } from "./index.ts";

const midnight = (at: Date) => new Date(at.getFullYear(), at.getMonth(), at.getDate()).getTime();

export const daysFrom = (iso: string, now = new Date()): number =>
  Math.round((midnight(new Date(iso)) - midnight(now)) / 86_400_000);

export const numbered = ({ locale }: Speech, many: number): string =>
  new Intl.NumberFormat(locale).format(many);

export function stamped({ locale }: Speech, iso: string, now = new Date()): string {
  const at = new Date(iso);
  const clock = new Intl.DateTimeFormat(locale, { hour: "2-digit", minute: "2-digit" }).format(at);
  if (daysFrom(iso, now) === 0) return clock;
  const day = new Intl.DateTimeFormat(locale, { weekday: "short", day: "numeric", month: "short" });
  return `${day.format(at)} ${clock}`;
}

export const lastSaid = ({ locale }: Speech, iso: string, now = new Date()): string =>
  new Intl.RelativeTimeFormat(locale, { numeric: "auto" }).format(
    Math.min(0, daysFrom(iso, now)),
    "day",
  );
