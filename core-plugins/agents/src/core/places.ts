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

export const newestFirst = (copies: readonly AgentBackup[]): AgentBackup[] =>
  [...copies].sort((one, two) => Number(one.pinned) - Number(two.pinned) || two.copy - one.copy);
