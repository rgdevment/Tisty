import { useEffect, useState } from "react";
import {
  type AskAnswer,
  type AskCard,
  type DiaryPolicy,
  type DiaryReach,
  diaryPolicy,
  diaryPolicySet,
  docAskAnswer,
} from "../api/documents";
import { fixedDay } from "../format";
import { fill, t, type Word } from "../locales";
import { saidPlainly } from "../refusal";
import type { Run, Word as Told } from "./Card";
import Card from "./Card";
import { Note } from "./RowNotes";
import { held as isHeld, type Working } from "./working";

const REACHES: [DiaryReach, Word][] = [
  ["closed", "diaryReachClosed"],
  ["ask", "diaryReachAsk"],
  ["open", "diaryReachOpen"],
];

const WAITING: [AskAnswer, Word][] = [
  ["once", "askOnce"],
  ["always", "askAlways"],
  ["no", "askNo"],
];

interface Props {
  busy: Working;
  quietly: Run;
  fail: (word?: Told) => void;
}

// «Ask me» stays out of reach until the log can keep it: before its date or with a computer behind.
const askBarred = (policy: DiaryPolicy): string | null => {
  if (policy.asksFrom) return fill("diaryAskFrom", fixedDay(policy.asksFrom));
  if (policy.behind.length > 0)
    return fill("diaryAskBehind", policy.behind.map((one) => `«${one}»`).join(", "));
  return null;
};

export default function AgentsDiary({ busy, quietly, fail }: Props) {
  const [policy, setPolicy] = useState<DiaryPolicy | null>(null);
  useEffect(() => {
    diaryPolicy()
      .then(setPolicy)
      .catch((e: unknown) => fail({ card: "diaryReach", text: saidPlainly(e) }));
  }, [fail]);
  if (!policy)
    return (
      <Card row="diaryReach" which="diaryReach">
        {null}
      </Card>
    );
  const held = isHeld(busy, "diaryReach");
  const barred = askBarred(policy);
  const choose = (agents: DiaryReach) =>
    quietly("diaryReach", () => diaryPolicySet(agents), setPolicy);
  const answer = (ask: AskCard, said: AskAnswer) =>
    quietly("diaryReach", () => docAskAnswer(ask.id, said), setPolicy);
  return (
    <Card row="diaryReach" which="diaryReach">
      <p className="text-[12.5px] text-soft">{t("agentsDiaryWhy")}</p>
      <span role="radiogroup" aria-label={t("agentsDiary")} className="mt-2 flex flex-wrap gap-1.5">
        {REACHES.map(([one, word]) => {
          const off = held || (one === "ask" && barred !== null && policy.agents !== "ask");
          return (
            <label
              key={one}
              className={`rounded-md border border-line px-2.5 py-0.5 text-[12.5px] text-soft has-checked:border-ink has-checked:bg-ink has-checked:text-bg has-focus-visible:outline-2 has-focus-visible:outline-accent ${
                off ? "cursor-default opacity-50" : "cursor-pointer hover:border-ink"
              }`}
            >
              <input
                type="radio"
                name="diary-reach"
                value={one}
                checked={policy.agents === one}
                disabled={off}
                onChange={() => choose(one)}
                className="sr-only"
              />
              {t(word)}
            </label>
          );
        })}
      </span>
      {barred && policy.agents !== "ask" && (
        <div className="mt-2">
          <Note kind="dep">{barred}</Note>
        </div>
      )}
      {policy.asks.length > 0 && (
        <div className="mt-3">
          <p className="text-[12.5px] font-semibold">{t("diaryAsksTitle")}</p>
          <ul className="mt-1.5 flex flex-col gap-1.5">
            {policy.asks.map((ask) => (
              <li
                key={ask.id}
                className="flex flex-wrap items-center justify-between gap-2 rounded-[10px] border border-hair px-3 py-2"
              >
                <span className="min-w-0 text-[12.5px]">
                  {fill(ask.answer ? "diaryAskLetIn" : "diaryAskedBy", ask.doc, ask.by)}
                </span>
                <span className="flex shrink-0 gap-1.5">
                  {(ask.answer ? ([["no", "askStop"]] as [AskAnswer, Word][]) : WAITING).map(
                    ([said, word]) => (
                      <button
                        key={said}
                        type="button"
                        disabled={held}
                        onClick={() => answer(ask, said)}
                        className="rounded-md border border-line px-2.5 py-0.5 text-[12.5px] text-soft hover:border-ink disabled:text-faint"
                      >
                        {t(word)}
                      </button>
                    ),
                  )}
                </span>
              </li>
            ))}
          </ul>
        </div>
      )}
    </Card>
  );
}
