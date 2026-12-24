import type { HTMLAttributes, ReactNode } from "react";
import type { Task } from "../core";
import { clockOf } from "../format";
import { edge } from "../quadrants";
import { shortName, wholeDay } from "../spreadDays";
import { HEAVY } from "./Ahead";
import { Pip, spokenLabel } from "./Spoke";

export type Look = "card" | "chip" | "line" | "small";

export interface Hand {
  held: string | null;
  over: string | null;
  grip: (task: Task, on?: string) => HTMLAttributes<HTMLButtonElement>;
}

const LOOKS: Record<Look, string> = {
  card: "items-start gap-1.5 rounded-md border border-transparent bg-sheet px-2 py-1.5 text-[13px] leading-snug hover:border-line dark:bg-active @max-[1040px]/week:px-1.5 @max-[1040px]/week:text-[12.5px]",
  chip: "h-8 max-w-72 items-center gap-2 rounded-md border border-transparent bg-sheet px-2.5 text-[13px] hover:border-line dark:bg-active",
  line: "items-center gap-2 rounded-md px-2 py-1.5 text-[13px] hover:bg-hover",
  small:
    "items-center gap-1 rounded-md px-1 text-[11.5px] leading-[15px] text-soft hover:bg-hover hover:text-ink",
};

const VOWEL = "aeiouáéíóúüàâèêëîïôùûœ";
const SYLLABLE = new RegExp(
  String.raw`(?<=\p{L}{3})(?<![cpstgw](?=h)|l(?=l)|r(?=r)|[bcfgkp](?=[lr])|[dt](?=r))(?=(?:ch|ll|rr|[bcfgkp][lr]|[dt]r|[^${VOWEL}\P{L}])[${VOWEL}])(?=\p{L}{3})`,
  "giu",
);

// WebView2 ships no hyphenation dictionary, so a word the narrow week can split carries its own break points.
export const syllabled = (title: string): string =>
  title.replace(/\p{L}{8,}/gu, (word) => word.replace(SYLLABLE, "\u00ad"));

// A word with break points sits in a box of its own: it moves whole to the next line, and splits only when wider than the column.
// The clamp counts such a box as one line, so the card also has a tallest.
const boxed = (title: string): ReactNode[] =>
  title.split(/(\s+)/).map((word, at) => {
    const cut = syllabled(word);
    if (cut === word) return word;
    return (
      // biome-ignore lint/suspicious/noArrayIndexKey: a title may repeat a word, and its place is all that tells them apart.
      <span key={at} className="inline-block max-w-full">
        {cut}
      </span>
    );
  });

export const MOVES = "Alt+ArrowLeft Alt+ArrowRight Alt+ArrowUp Alt+ArrowDown Alt+Delete";

const ringed = (task: Task): string =>
  task.resolved
    ? "border-hue-teal"
    : task.deadline
      ? "border-hue-amber"
      : edge(task.priority ?? "unset");

interface Props {
  task: Task;
  hand: Hand;
  look: Look;
  on?: string;
  beside?: string;
}

export default function SpreadCard({ task, hand, look, on, beside }: Props) {
  const small = look === "small";
  return (
    <button
      type="button"
      aria-label={spokenLabel(task)}
      aria-keyshortcuts={MOVES}
      title={look === "line" ? undefined : task.title}
      data-task={task.id}
      {...hand.grip(task, on)}
      className={`flex w-full min-w-0 touch-none text-left select-none ${LOOKS[look]} ${
        hand.held === task.id ? "cursor-grabbing opacity-30" : "cursor-grab"
      }`}
    >
      <span
        aria-hidden="true"
        className={`flex shrink-0 items-center justify-center rounded-full border-[1.5px] ${
          small ? "size-2" : look === "card" ? "mt-0.5 size-3.5" : "size-4"
        } ${ringed(task)}`}
      >
        {!small && <Pip task={task} />}
      </span>
      <span
        className={`min-w-0 ${look === "card" ? "line-clamp-4 max-h-[8lh] break-words @max-[1040px]/week:line-clamp-5" : "truncate"}`}
      >
        {task.date?.has_time && !small && (
          <>
            <span className="mr-0.5 text-[11.5px] text-faint tabular-nums">
              {clockOf(task.date)}
            </span>{" "}
          </>
        )}
        {look === "card" ? boxed(task.title) : task.title}
      </span>
      {beside && (
        <span className="ml-auto max-w-40 shrink-0 truncate pl-3 text-[11.5px] text-faint">
          {beside}
        </span>
      )}
    </button>
  );
}

interface LoadProps {
  many: number;
  now?: boolean;
  heavy?: boolean;
}

export function Load({ many, now, heavy }: LoadProps) {
  if (many < (heavy ? HEAVY : 1)) return null;
  return (
    <span
      className={`text-[11.5px] font-normal tabular-nums ${now ? "text-accent" : "text-faint"}`}
    >
      {many}
    </span>
  );
}

export const lit = (over: boolean): string =>
  over ? "bg-accent-soft ring-2 ring-accent/40 ring-inset" : "";

export function DayDrops({ days, hand }: { days: string[]; hand: Hand }) {
  return (
    <div className="flex min-w-0 flex-1 flex-wrap gap-1.5">
      {days.map((key) => (
        <span
          key={key}
          data-day={key}
          title={wholeDay(key)}
          className={`rounded-md border border-dashed px-2 py-1 text-[11.5px] tabular-nums ${
            hand.over === key ? `border-accent text-accent ${lit(true)}` : "border-line text-soft"
          }`}
        >
          {shortName(key)} {Number(key.slice(8))}
        </span>
      ))}
    </div>
  );
}
