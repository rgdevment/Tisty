import type { AgentWhom, SkillFolder } from "tisty-api";
import { made, place, say } from "../../sdk/draw.ts";
import type { Plan } from "../core/card.ts";
import { whomOf } from "../core/places.ts";
import type { Speech, Word } from "../words/index.ts";
import type { Now, With } from "./actions.ts";
import type { Fold } from "./folding.ts";
import { chips, readOnly, unread } from "./parts.ts";
import { fileSaid } from "./saying/places.ts";

const CHOICES: readonly { to: AgentWhom; label: Word; said: Word }[] = [
  { to: "global", label: "agentForAll", said: "skillWhomAllSaid" },
  { to: "claude", label: "skillWhomClaude", said: "skillWhomClaudeSaid" },
  { to: "shared", label: "skillWhomShared", said: "skillWhomSharedSaid" },
];

const CHANGE = {
  add: { sign: "+", word: "skillChange+" },
  keep: { sign: "=", word: "skillChange=" },
  leave: { sign: "-", word: "skillChange-" },
} as const;

function planned({ change, folder, readers }: SkillFolder, { t }: Speech): HTMLElement {
  const { sign, word } = CHANGE[change];
  return made(
    "li",
    { className: change },
    made(
      "div",
      {},
      made("span", {}, sign),
      made("code", { title: fileSaid(folder) }, fileSaid(folder)),
    ),
    made("div", { className: "chips" }, ...chips(readers), made("small", {}, t(word))),
  );
}

function choice({ to, label, said }: (typeof CHOICES)[number], pick: () => void) {
  const radio = made("input", { type: "radio", name: "whom", onchange: pick });
  const name = made("span");
  const best = made("small");
  const title = made("span", { className: "name" }, name);
  const about = made("span");
  const one = made("label", {}, radio, made("span", {}, title, about));
  return (picked: AgentWhom, { t }: Speech): HTMLElement => {
    say(name, t(label));
    say(best, t("skillRecommended"));
    place(title, [name, to === "global" ? best : null]);
    say(about, t(said));
    radio.checked = picked === to;
    return one;
  };
}

/** Asks whom a skill is for, and shows what each choice would write before anything is. */
export function whomAsk({ act }: With, fold: Fold<AgentWhom>) {
  const choices = CHOICES.map((one) => choice(one, () => fold.show(one.to)));
  const legend = made("legend", { className: "unseen" });
  const all = made("fieldset", {}, legend);
  const written = made("p", { className: "about" });
  const none = made("p", { className: "none" });
  const list = made("ul", { className: "plan" });
  const unseen = unread("trouble", act.retry);
  const note = made("p", { className: "note" });
  const cancel = made("button", { type: "button", onclick: () => fold.close() });
  const save = made("button", {
    type: "button",
    className: "main",
    onclick: async () => {
      if (fold.open && (await act.moveSkill(fold.open))) fold.close();
    },
  });
  const foot = made("div", { className: "actions" }, cancel, save);
  const one = made("div", { className: "whom" });

  const shown = ({ folders, unseen: why }: Plan, busy: boolean, { t }: Speech): HTMLElement => {
    if (why) return unseen({ what: t("skillPlanUnread"), why }, busy, t("retry"));
    return folders.length > 0 ? list : none;
  };

  return (picked: AgentWhom, { read, busy, plan, words }: Now): HTMLElement => {
    say(legend, words.t("agentForWhom"));
    place(all, [legend, ...choices.map((draw) => draw(picked, words))]);
    say(written, words.t("skillWritten"));
    say(none, words.t("skillWrittenNone"));
    readOnly(
      list,
      (plan?.answer?.folders ?? []).map((row) => planned(row, words)),
    );
    say(note, words.t("skillWhomNote"));
    say(cancel, words.t("cancel"));
    say(save, words.t("skillSave"));
    const isSeen = plan?.isNow && plan.answer?.unseen === null;
    save.disabled = picked === whomOf(read.doc.level) || busy || !isSeen;
    place(one, [all, written, plan?.answer ? shown(plan.answer, busy, words) : null, note, foot]);
    return one;
  };
}
