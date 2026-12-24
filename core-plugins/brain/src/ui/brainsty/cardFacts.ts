import type { StepsCount } from "tisty-api";
import { type Card, type Neuron, TIES, type Tie } from "../../brainsty";
import { dayOf, numbered, weigh } from "../../format";
import { fill, t } from "../../locales";
import { stepsWaiting } from "../stepsWaiting";
import { standingOf } from "./looks";

export type Fact = [label: string, value: string];

export const CARDED = new Set(["doc", "page", "task"]);

// A task's day has no hour, and read as midnight in UTC it would fall on the day before here.
const onDay = (iso: string): string => dayOf(`${iso}T00:00:00`);

const sizeOf = (card: Card): string | null => {
  if (card.bytes === null) return null;
  return card.words
    ? fill("brainstyFactWords", weigh(card.bytes), numbered(card.words))
    : weigh(card.bytes);
};

const stateOf = (neuron: Neuron, card: Card): string => {
  const state = t(`brainstyStanding_${standingOf(neuron)}`);
  const due = card.standing;
  return due && due !== "undated" ? `${state} · ${t(`brainstyDue_${due}`)}` : state;
};

const stepsOf = ({ done, total, saidDone }: StepsCount): string => {
  const ticked = fill("brainstyFactStepsDone", numbered(done), numbered(total));
  return saidDone ? `${ticked} · ${stepsWaiting(numbered(saidDone))}` : ticked;
};

export function factsOf(neuron: Neuron, card: Card): Fact[] {
  const size = sizeOf(card);
  const facts: (Fact | null)[] =
    neuron.kind === "task"
      ? [
          [t("brainstyFactState"), stateOf(neuron, card)],
          card.day ? [t("brainstyFactDate"), onDay(card.day)] : null,
          card.deadline ? [t("brainstyFactDeadline"), onDay(card.deadline)] : null,
          card.partOf ? [t("brainstyFactPartOf"), card.partOf.title] : null,
          card.parts.length ? [t("brainstyFactParts"), numbered(card.parts.length)] : null,
          card.steps ? [t("brainstyFactSteps"), stepsOf(card.steps)] : null,
          card.source ? [t("brainstyFactSource"), card.source] : null,
        ]
      : [
          card.pageOf ? [t("brainstyFactBook"), card.pageOf.title] : null,
          card.changedAt ? [t("brainstyFactWrote"), dayOf(card.changedAt)] : null,
          card.createdAt ? [t("brainstyFactMade"), dayOf(card.createdAt)] : null,
          size ? [t("brainstyFactSize"), size] : null,
          card.language ? [t("brainstyFactLanguage"), card.language.toUpperCase()] : null,
        ];
  return facts.filter((one): one is Fact => one !== null);
}

const USES = TIES.indexOf("uses");

export function usersOf(
  network: { nodes: readonly Neuron[]; edges: readonly (readonly number[])[] },
  file: number,
  hidden: readonly boolean[],
): Neuron[] {
  const users = network.edges.flatMap(([from, to, code]) =>
    code === USES && to === file && !hidden[from] ? [network.nodes[from]] : [],
  );
  return users.sort((one, other) => one.title.localeCompare(other.title));
}

export function tiesAt(edges: readonly (readonly number[])[], node: number): [Tie, number][] {
  const counts = new Map<Tie, number>();
  for (const [from, to, code] of edges) {
    const tie = TIES[code];
    if (tie && (from === node || to === node)) counts.set(tie, (counts.get(tie) ?? 0) + 1);
  }
  return TIES.flatMap((tie) => (counts.has(tie) ? [[tie, counts.get(tie) ?? 0]] : []));
}
