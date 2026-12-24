import type {
  Asked,
  Card,
  Class,
  PausedUpdate,
  Place,
  Provenance,
  Row,
  Shelved,
  Warning,
} from "../api/pluginKeeping";
import { chainOf, fill, t, type Word } from "../locales";
import { saidPlainly } from "../refusal";

const capital = (part: string): string => part.charAt(0).toUpperCase() + part.slice(1);

const keyOf = (prefix: string, parts: string[]): string => prefix + parts.map(capital).join("");

const known = (key: string): key is Word => t(key as Word) !== key;

export const canOf = (id: string): string => {
  const key = keyOf("pluginCan", id.split(/[.-]/));
  return known(key) ? t(key) : id;
};

export const CLASS_WORD: Record<Class, Word> = {
  minimal: "pluginClassMinimal",
  medium: "pluginClassMedium",
  risky: "pluginClassRisky",
  critical: "pluginClassCritical",
};

export const FROM_WORD: Record<Provenance, Word> = {
  loose: "pluginFromLoose",
  listed: "pluginFromListed",
  reviewed: "pluginFromReviewed",
  reviewedToChangeTisty: "pluginFromReviewedToChangeTisty",
};

const HEARD: Record<string, Word> = {
  tasks: "pluginHearTasks",
  docs: "pluginHearDocs",
  links: "pluginHearLinks",
  sync: "pluginHearSync",
};

const ABOUT_A_PERMISSION = new Set(["overCeiling", "notOffered", "warningUnread", "notYet"]);

export const refusedAs = (code: string, about?: string | null): string => {
  const key = keyOf("pluginNo", [code]);
  if (!known(key)) return saidPlainly({ code });
  const named = about && ABOUT_A_PERMISSION.has(code) ? canOf(about) : about;
  return fill(key, named ?? "");
};

export const troubleOf = (problem: unknown): string => {
  const refusal = problem as { code?: unknown; name?: unknown } | undefined;
  return typeof refusal?.code === "string"
    ? refusedAs(refusal.code, typeof refusal.name === "string" ? refusal.name : null)
    : saidPlainly(problem);
};

const TYPES: ReadonlyMap<string, Word> = new Map([
  ["diary", "diary"],
  ["ideas", "brainstorm"],
]);

export const typeSaid = (type: string): string => {
  const word = TYPES.get(type);
  return word ? t(word) : type;
};

export const reachSaid = (asked: Asked): string | undefined => {
  const reach = asked.reach;
  if (reach === "everything") return undefined;
  if (reach === "diary") return t("pluginReachDiary");
  if ("root" in reach) return t("pluginReachAgents");
  if ("hosts" in reach) return fill("pluginHosts", reach.hosts.join(", "));
  if ("event" in reach) return HEARD[reach.event] ? t(HEARD[reach.event]) : reach.event;
  if ("type" in reach) return fill("pluginReachType", typeSaid(reach.type));
  if ("list" in reach) return fill("pluginScopeSuggested", reach.list);
  return fill("pluginScopeSuggested", reach.folder);
};

// A plugin that named a place gets a real one picked by the person, never all of them.
export const mustPick = (asked: Asked): boolean =>
  asked.chosen !== null && asked.reach !== "everything";

export const mayLeave = (asked: readonly Asked[]): boolean =>
  asked.some((one) => one.id === "ui.sheets-others") &&
  asked.some((one) => one.id === "network.fetch");

const suggested = (asked: Asked): string | undefined => {
  const reach = asked.reach;
  if (reach === "everything" || reach === "diary") return undefined;
  if ("list" in reach) return reach.list;
  if ("folder" in reach) return reach.folder;
  return undefined;
};

const leafOf = (name: string): string => name.split(" / ").pop() ?? name;

// A folder is shown by its path, so the suggested name may match its last part, when only one does.
export const firstPick = (asked: Asked, places: Place[]): string | undefined => {
  const named = suggested(asked)?.toLocaleLowerCase();
  if (!named) return undefined;
  const whole = places.find((place) => place.name.toLocaleLowerCase() === named);
  if (whole) return whole.id;
  const leaves = places.filter((place) => leafOf(place.name).toLocaleLowerCase() === named);
  return leaves.length === 1 ? leaves[0].id : undefined;
};

/** What a card says of itself in the language Tisty speaks, then in English, then in the manifest's words. */
export const saidOf = (card: Card, what: "name" | "description"): string =>
  chainOf()
    .map((tag) => card.locales?.[tag]?.[what])
    .find((one) => one !== undefined) ?? card[what];

export const taken = (card: Card, marked: readonly string[]): Asked[] =>
  card.optional.filter((one) => marked.includes(one.key));

export const basic = (asked: Asked): boolean => asked.class === "minimal" && !asked.chosen;

export const placed = (asked: Asked[], within: Record<string, string>): boolean =>
  asked.every((one) => !mustPick(one) || Boolean(within[one.key]));

export const kept = (asked: Asked[], within: Record<string, string>): Record<string, string> =>
  Object.fromEntries(
    asked.flatMap((one) => (one.chosen && within[one.key] ? [[one.key, within[one.key]]] : [])),
  );

export const allowing = (plugin: string, permission: string): string => {
  const can = canOf(permission);
  return fill("pluginAllowTitle", plugin, can.charAt(0).toLocaleLowerCase() + can.slice(1));
};

export const warnSaid = (warning: Warning): Word =>
  warning.class === "critical" ? "pluginWarnCritical" : "pluginWarnRisky";

export const warningFor = (official: boolean, asked: Asked): Warning | null =>
  !official && (asked.class === "risky" || asked.class === "critical")
    ? { class: asked.class, ids: [asked.id] }
    : null;

const plain = (said: string): string =>
  said
    .toLowerCase()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "");

// Searched here, on the directory already kept: nothing of what the person types leaves the computer.
const answering = <One>(all: readonly One[], asked: string, said: (one: One) => string): One[] => {
  const words = plain(asked).split(/\s+/).filter(Boolean);
  return all.filter((one) => {
    const has = plain(said(one));
    return words.every((word) => has.includes(word));
  });
};

export const matching = (entries: readonly Shelved[], asked: string): Shelved[] =>
  answering(entries, asked, (one) => [one.name, one.description ?? "", ...one.tags].join(" "));

export const found = (rows: readonly Row[], asked: string): Row[] =>
  answering(rows, asked, (one) =>
    [one.name, one.says?.description ?? "", one.says?.author ?? ""].join(" "),
  );

export const stoppedNow = (row: Row, paused: PausedUpdate | null): boolean =>
  row.stopped && row.standing === "ready" && !paused;

export const turnedOffNow = (row: Row, paused: PausedUpdate | null): boolean =>
  row.turnedOff === true && row.standing === "ready" && !paused;

export const withdrawnNow = (row: Row): Row["withdrawn"] =>
  row.standing === "ready" ? row.withdrawn : null;

export interface Shut {
  readonly state: Word;
  readonly urgent: boolean;
  readonly why: string;
}

const WITHDRAWN = {
  security: "pluginWithdrawnSecurity",
  terms: "pluginWithdrawnTerms",
} as const satisfies Record<NonNullable<Row["withdrawn"]>["reason"], Word>;

export const lackedBy = (row: Row): Asked[] =>
  row.standing === "short" ? row.off.filter((one) => one.required) : [];

/** Why this one is not open, in the words its settings give; nothing when it is, or when it only waits with the rest. */
export const shutFor = (row: Row, paused: PausedUpdate | null): Shut[] => {
  const withdrawn = withdrawnNow(row);
  const waits = (why: string): Shut => ({ state: "pluginPaused", urgent: false, why });
  return [
    ...(row.standing === "disabled" && row.why && !paused
      ? [waits(refusedAs(row.why, row.about))]
      : []),
    ...(row.standing === "short" && !paused
      ? [
          waits(
            fill(
              "pluginShortWhy",
              lackedBy(row)
                .map((one) => canOf(one.id))
                .join(" · "),
            ),
          ),
        ]
      : []),
    ...(row.failed
      ? [{ state: "pluginFailed", urgent: true, why: t("pluginFailedWhy") } as const]
      : []),
    ...(paused ? [waits(fill("pluginPausedWhy", paused.version))] : []),
    ...(withdrawn ? [waits(fill(WITHDRAWN[withdrawn.reason], withdrawn.why))] : []),
    ...(turnedOffNow(row, paused)
      ? [{ state: "pluginTurnedOff", urgent: false, why: t("pluginTurnedOffWhy") } as const]
      : []),
    ...(stoppedNow(row, paused)
      ? [{ state: "pluginStopped", urgent: true, why: t("pluginStoppedWhy") } as const]
      : []),
  ];
};

/** Running, or about to with the next list: what its switch says. */
export const isOn = (row: Row, paused: PausedUpdate | null): boolean =>
  row.standing === "ready" &&
  !row.failed &&
  !row.stopped &&
  row.turnedOff !== true &&
  !row.withdrawn &&
  !paused;

/** Its switch does something: what waits for an answer or does not fit here is not mended by turning it on. */
export const mayTurn = (row: Row, paused: PausedUpdate | null): boolean =>
  row.standing === "ready" && !paused && (!row.failed || row.official);

export const leftOutNow = (row: Row, paused: PausedUpdate | null): boolean =>
  row.failed && row.official && row.standing === "ready" && !paused;
