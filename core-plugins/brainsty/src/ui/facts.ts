import type { StepsCount } from "tisty-api";
import type { Card, Neuron } from "../core/network.ts";
import { standingOf } from "../core/standing.ts";
import { counted, dayOf, numbered, WORDS, weigh } from "../words/format.ts";
import { fill, t } from "../words/index.ts";

export type Fact = [label: string, value: string];

export const CARDED = new Set(["doc", "page", "task"]);

// A task's day has no hour, and read as midnight in UTC it would fall on the day before here.
const onDay = (iso: string): string => dayOf(`${iso}T00:00:00`);

const sizeOf = (card: Card): string | null => {
  if (card.bytes === null) return null;
  return card.words
    ? fill("brainstyFactWords", weigh(card.bytes), counted(card.words, WORDS))
    : weigh(card.bytes);
};

const stateOf = (neuron: Neuron, card: Card): string => {
  const state = t(`brainstyStanding_${standingOf(neuron)}`);
  const due = card.standing;
  return due && due !== "undated" ? `${state} · ${t(`brainstyDue_${due}`)}` : state;
};

const stepsOf = ({ done, total, saidDone }: StepsCount): string => {
  const ticked = fill("brainstyFactStepsDone", numbered(done), numbered(total));
  return saidDone ? `${ticked} · ${fill("stepsWaiting", numbered(saidDone))}` : ticked;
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
