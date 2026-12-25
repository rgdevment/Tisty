import type { AgentBackup, AgentDoc, AgentPlace, AgentWhom } from "tisty-api";

export const touched = (place: AgentPlace): boolean =>
  ["outside", "both", "unproven"].includes(place.state.kind);

export const wroteOf = (places: readonly AgentPlace[]): string | null =>
  places
    .flatMap((one) => (one.changedAt ? [one.changedAt] : []))
    .sort((one, two) => Date.parse(two) - Date.parse(one))[0] ?? null;

export const readersOf = (places: readonly AgentPlace[]): string[] => [
  ...new Set(
    places
      .filter((one) => one.state.kind !== "fronted")
      .flatMap((one) => (one.readers.length > 0 ? one.readers : [one.name])),
  ),
];

export const whomOf = (level: string): AgentWhom =>
  level === "global" || level === "claude" ? level : "shared";

export const reachesOthers = (doc: AgentDoc): boolean =>
  doc.level === "global" || doc.places.length > 1;

const namesOf = (places: readonly AgentPlace[]): string =>
  [...new Set(places.map((one) => one.name))].join(", ");

/** The other copies a file brought in is written to next, and the ones that changed outside too and so wait. */
export const reachOf = (doc: AgentDoc, path: string) => {
  const others = doc.places.filter((one) => one.path !== path);
  return {
    also: namesOf(others.filter(({ state }) => ["synced", "pending"].includes(state.kind))),
    waits: namesOf(others.filter(touched)),
  };
};

export const newestFirst = (copies: readonly AgentBackup[]): AgentBackup[] =>
  [...copies].sort((one, two) => Number(one.pinned) - Number(two.pinned) || two.copy - one.copy);
