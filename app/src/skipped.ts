import { hushedHere, hushSaid, skillsBehind, unhush } from "./agentsAmiss";
import type { TistySkills } from "./agentsSync";
import type { Checked, Item, Step, Waiting } from "./attention";
import type { Word } from "./locales";
import { stored } from "./stored";

export type Exit = "skip" | "version" | "machine" | "week" | "month" | "never";

export const EXIT_SAID: Record<Exit, Word> = {
  skip: "skipIt",
  version: "skipVersion",
  machine: "skipMachine",
  week: "skipWeek",
  month: "skipMonth",
  never: "skipNever",
};

const DAY = 86_400_000;
const DAYS: Partial<Record<Exit, number>> = { week: 7, month: 30 };

/** What a notice said when it was put away; it comes back once it says anything else, or `until` is over. */
interface Skip {
  said: string[];
  until?: number;
  always?: boolean;
}

export type Skips = Record<string, Skip>;

const strings = (all: unknown): string[] =>
  Array.isArray(all) ? all.filter((one) => typeof one === "string") : [];

export const skippedHere = stored<Skips>("tisty.notices.skipped", (kept) =>
  Object.fromEntries(
    Object.entries(kept).flatMap(([key, one]) => {
      if (!one || typeof one !== "object") return [];
      const { said, until, always } = one as Record<string, unknown>;
      const skip: Skip = { said: strings(said) };
      if (typeof until === "number") skip.until = until;
      if (always === true) skip.always = true;
      return [[key, skip]];
    }),
  ),
);

const keep = (more: Skips) => skippedHere.put({ ...skippedHere.current(), ...more });

const drop = (keys: string[]) => {
  const now = skippedHere.current();
  if (!keys.some((key) => key in now)) return;
  skippedHere.put(Object.fromEntries(Object.entries(now).filter(([key]) => !keys.includes(key))));
};

const LOST = "agents-lost";
const MACHINE = "machine-";

export const machineKey = ({ id }: Pick<Waiting, "id">): string => `${MACHINE}${id}`;

// The sidebar already keeps which agents were put off, so the overview reads and writes that same list.
export const skip = ({ key, prints = [] }: Item, how: Exit, now = Date.now()) => {
  if (key === LOST) return hushSaid(prints);
  const days = DAYS[how];
  keep({
    [key]: {
      said: prints,
      ...(days && { until: now + days * DAY }),
      ...(how === "never" && { always: true }),
    },
  });
};

export const recover = ({ key, prints = [] }: Item) =>
  key === LOST ? unhush(prints) : drop([key]);

const away = (item: Item, skips: Skips, now: Date): boolean => {
  if (!item.exits) return false;
  const kept = item.key === LOST ? hushedHere.current() : skips[item.key];
  if (!kept) return false;
  const { said, until, always }: Skip = kept;
  if (always) return true;
  if (until !== undefined && now.getTime() >= until) return false;
  return (item.prints ?? []).every((one) => said.includes(one));
};

export const parted = (items: Item[] | null, skips: Skips, now = new Date()) => ({
  items: items?.filter((one) => !away(one, skips, now)) ?? null,
  skipped: items?.filter((one) => away(one, skips, now)) ?? [],
});

export const stepName = ({ key }: Step) => `step-${key}`;

export const skipSteps = (steps: Step[]) =>
  keep(
    Object.fromEntries(
      steps.filter((one) => !one.done).map((one) => [stepName(one), { said: [], always: true }]),
    ),
  );

export const recoverStep = (step: Step) => drop([stepName(step)]);

export const partedSteps = (steps: Step[] | null, skips: Skips) => {
  const gone = (one: Step) => !one.done && stepName(one) in skips;
  return {
    steps: steps?.filter((one) => !gone(one)) ?? null,
    skippedSteps: steps?.filter(gone) ?? [],
  };
};

export interface Looked {
  phrase?: string;
  checked: Checked | null;
  machines: Waiting[] | null;
  skills: TistySkills | null;
}

/** What was mended is said again if it breaks once more, even the same way. Only what was really read counts as mended. */
export const forgetMended = ({ phrase, checked, machines, skills }: Looked) => {
  const kept = skippedHere.current();
  const mended = Object.keys(kept).filter(
    (key) =>
      (key === "phrase" && phrase && phrase !== "loose") ||
      (key === "agents-skills" && skills && !skillsBehind(skills)) ||
      (key.startsWith(MACHINE) && machines?.every((one) => machineKey(one) !== key)),
  );
  drop(mended);
  const { health } = kept;
  if (!health || !checked || checked.missed) return;
  const said = health.said.filter((one) => checked.prints.includes(one));
  if (said.length === 0) drop(["health"]);
  else if (said.length < health.said.length) keep({ health: { ...health, said } });
};
