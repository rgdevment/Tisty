/// <reference lib="es2021.intl" />
import type { Task } from "./core";
import { locale } from "./locales";

export const WEEK = 7;
export const RIVER = 120;

export type Carried = Map<string, Task[]>;

export const stamp = (at: Date): string =>
  `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, "0")}-${String(at.getDate()).padStart(2, "0")}`;

export const dayOne = (key: string): Date => {
  const [year, month, day] = key.split("-").map(Number);
  return new Date(year, month - 1, day);
};

export const daysOn = (key: string, by: number): string => {
  const at = dayOne(key);
  return stamp(new Date(at.getFullYear(), at.getMonth(), at.getDate() + by));
};

export const monthsOn = (key: string, by: number): string => {
  const at = dayOne(key);
  return stamp(new Date(at.getFullYear(), at.getMonth() + by, 1));
};

export const mondayOf = (key: string): string => daysOn(key, -((dayOne(key).getDay() + 6) % WEEK));

export const walk = (from: string, many: number): string[] =>
  Array.from({ length: many }, (_, by) => daysOn(from, by));

export const monthDays = (month: string): string[] => {
  const first = mondayOf(month);
  const last = daysOn(monthsOn(month, 1), -1);
  const five = walk(first, 5 * WEEK);
  return five.includes(last) ? five : walk(first, 6 * WEEK);
};

export const resting = (key: string): boolean => dayOne(key).getDay() % 6 === 0;

export const sameMonth = (one: string, two: string): boolean => one.slice(0, 7) === two.slice(0, 7);

export const dayOfTask = (task: Task): string | undefined => task.date?.at.slice(0, 10);

export const carriedOf = (tasks: Task[]): Carried => {
  const held: Carried = new Map();
  const put = (key: string, task: Task) => {
    const mine = held.get(key);
    if (mine) mine.push(task);
    else held.set(key, [task]);
  };
  for (const task of tasks) {
    if (task.repeat) continue;
    const on = dayOfTask(task);
    const owed = task.deadline?.at.slice(0, 10);
    if (on) put(on, task);
    if (owed && owed !== on) put(owed, task);
  }
  for (const mine of held.values()) {
    mine.sort((a, b) => (a.date?.at ?? "").localeCompare(b.date?.at ?? ""));
  }
  return held;
};

export const waitingOf = (tasks: Task[]): Task[] =>
  tasks.filter((one) => !one.date && !one.deadline && !one.repeat);

export const freeAfter = (carried: Carried, on: string, today: string): string | undefined => {
  const next = daysOn(on, 1);
  return walk(next < today ? today : next, RIVER).find((key) => !carried.get(key)?.length);
};

export interface Dated {
  on: string;
  task: Task;
}

export const datedIn = (carried: Carried, days: string[]): Dated[] =>
  days.flatMap((on) => (carried.get(on) ?? []).map((task) => ({ on, task })));

export const oncePerTask = (all: Dated[]): Dated[] =>
  all.filter(({ task }, at) => all.findIndex((one) => one.task.id === task.id) === at);

export const datedBefore = (carried: Carried, day: string): Dated[] =>
  oncePerTask(
    datedIn(
      carried,
      [...carried.keys()].filter((key) => key < day).sort((a, b) => a.localeCompare(b)),
    ),
  );

export interface Stretch {
  days: string[];
  free: boolean;
}

export const agendaOf = (carried: Carried, from: string, today: string): Stretch[] => {
  const out: Stretch[] = [];
  for (const key of walk(from, RIVER)) {
    const free = key !== today && !carried.get(key)?.length;
    const last = out[out.length - 1];
    if (free && last?.free) last.days.push(key);
    else out.push({ days: [key], free });
  }
  return out;
};

const SHAPES = {
  short: { weekday: "short" },
  long: { weekday: "long" },
  date: { day: "numeric", month: "long" },
  dated: { day: "numeric", month: "long", year: "numeric" },
  whole: { weekday: "long", day: "numeric", month: "long", year: "numeric" },
  moon: { month: "long", year: "numeric" },
} as const satisfies Record<string, Intl.DateTimeFormatOptions>;

const made = new Map<string, Intl.DateTimeFormat>();

const shaped = (shape: keyof typeof SHAPES): Intl.DateTimeFormat => {
  const key = `${locale()} ${shape}`;
  const kept = made.get(key) ?? new Intl.DateTimeFormat(locale(), SHAPES[shape]);
  made.set(key, kept);
  return kept;
};

export const capital = (said: string): string => said.charAt(0).toUpperCase() + said.slice(1);

export const shortName = (key: string): string => shaped("short").format(dayOne(key));

export const longName = (key: string): string => shaped("long").format(dayOne(key));

export const wholeDay = (key: string): string => shaped("whole").format(dayOne(key));

export const moonOf = (key: string): string => capital(shaped("moon").format(dayOne(key)));

const dating = (keys: string[], today: string) =>
  shaped(keys.every((key) => key.slice(0, 4) === today.slice(0, 4)) ? "date" : "dated");

export const dateSaid = (key: string, today: string): string =>
  dating([key], today).format(dayOne(key));

export const rangeSaid = (from: string, to: string, today: string): string =>
  dating([from, to], today).formatRange(dayOne(from), dayOne(to));

export const dayNumber = (key: string): number => dayOne(key).getDate();

export const nextDayName = (): string =>
  capital(new Intl.RelativeTimeFormat(locale(), { numeric: "auto" }).format(1, "day"));
