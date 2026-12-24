import type { AgentWhom, SkillFolder } from "tisty-api";
import { made, place, say } from "../../sdk/draw.ts";
import { latest } from "../core/latest.ts";
import { whomOf } from "../core/places.ts";
import { folderOf } from "../core/skill-head.ts";
import type { Word, Words } from "../words/index.ts";
import type { Now, With } from "./actions.ts";
import { chips, readOnly } from "./parts.ts";

const CHOICES: readonly { to: AgentWhom; label: Word; said: Word }[] = [
  { to: "global", label: "agentForAll", said: "skillWhomAllSaid" },
  { to: "claude", label: "skillWhomClaude", said: "skillWhomClaudeSaid" },
  { to: "codex", label: "skillWhomShared", said: "skillWhomSharedSaid" },
];

const CHANGE = {
  add: { sign: "+", word: "skillChange+" },
  keep: { sign: "=", word: "skillChange=" },
  leave: { sign: "-", word: "skillChange-" },
} as const;

function planned({ change, folder, readers }: SkillFolder, { t }: Words): HTMLElement {
  const { sign, word } = CHANGE[change];
  return made(
    "li",
    { className: change },
    made("div", {}, made("span", {}, sign), made("code", { title: folder }, folder)),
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
  return (picked: AgentWhom, { t }: Words): HTMLElement => {
    say(name, t(label));
    say(best, t("skillRecommended"));
    place(title, [name, to === "global" ? best : null]);
    say(about, t(said));
    radio.checked = picked === to;
    return one;
  };
}

/** Asks whom a skill is for, and shows what each choice would write before anything is. */
export function whomAsk({ act, redraw }: With) {
  let to: AgentWhom | null = null;
  let plan: readonly SkillFolder[] | null = null;
  const plans = latest(act.planOf, (found) => {
    plan = found;
    redraw();
  });
  let asked = "";
  const choices = CHOICES.map((one) =>
    choice(one, () => {
      to = one.to;
      redraw();
    }),
  );
  let close = () => {};
  const legend = made("legend", { className: "unseen" });
  const all = made("fieldset", {}, legend);
  const written = made("p", { className: "about" });
  const none = made("p", { className: "none" });
  const list = made("ul", { className: "plan" });
  const note = made("p", { className: "note" });
  const cancel = made("button", { type: "button", onclick: () => close() });
  const save = made("button", {
    type: "button",
    className: "main",
    onclick: async () => {
      if (to && (await act.moveSkill(to))) close();
    },
  });
  const foot = made("div", { className: "actions" }, cancel, save);
  const one = made("div", { className: "whom" });

  return (start: AgentWhom, onClose: () => void, { read, busy, words }: Now): HTMLElement => {
    const { doc } = read;
    const from = whomOf(doc.level);
    const picked = to ?? start;
    to = picked;
    close = onClose;
    const wanted = [folderOf(doc), picked, from] as const;
    if (asked !== String(wanted)) {
      asked = String(wanted);
      void plans(...wanted);
    }
    say(legend, words.t("agentForWhom"));
    place(all, [legend, ...choices.map((draw) => draw(picked, words))]);
    say(written, words.t("skillWritten"));
    say(none, words.t("skillWrittenNone"));
    readOnly(
      list,
      (plan ?? []).map((row) => planned(row, words)),
    );
    say(note, words.t("skillWhomNote"));
    say(cancel, words.t("cancel"));
    say(save, words.t("skillSave"));
    save.disabled = picked === from || busy;
    place(one, [all, written, plan && (plan.length > 0 ? list : none), note, foot]);
    return one;
  };
}
