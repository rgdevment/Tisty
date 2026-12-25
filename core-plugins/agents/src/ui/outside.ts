import type { AgentHand, AgentPlace, AgentWrote } from "tisty-api";
import { made, place, say } from "../../sdk/draw.ts";
import type { Compared } from "../core/card.ts";
import { latest } from "../core/latest.ts";
import { reachesOthers, reachOf } from "../core/places.ts";
import { stamped } from "../words/format.ts";
import type { Speech, Word } from "../words/index.ts";
import type { Now, With } from "./actions.ts";
import { glyph } from "./icons.ts";
import { compared as comparing } from "./lines.ts";
import { button, line, readOnly, sometimes } from "./parts.ts";
import { fileSaid } from "./saying/places.ts";

const HAND: Record<Exclude<AgentHand, "agent">, Word> = {
  here: "agentSideHere",
  elsewhere: "agentSideElsewhere",
  earlier: "agentSideEarlier",
  outside: "agentSideUnknown",
};

const when = (who: string, at: string | null, words: Speech): string =>
  at ? words.fill("agentSideWhen", who, stamped(words, at)) : who;

function inTisty({ hand, via, at }: AgentWrote, words: Speech): string {
  const who =
    hand === "agent"
      ? words.fill("agentSideAgent", via ?? words.t("anAssistant"))
      : words.t(HAND[hand]);
  return words.fill("agentSideTisty", when(who, at, words));
}

const inFile = ({ changedAt }: AgentPlace, words: Speech): string =>
  words.fill("agentSideFile", when(words.t("agentSideOutside"), changedAt, words));

const titleOf = ({ state }: AgentPlace): Word => {
  if (state.kind === "both") return "agentBothSaid";
  return state.kind === "unproven" ? "agentUnprovenSaid" : "agentOutsideSaid";
};

const bringWord = ({ state, shared }: AgentPlace): Word | null => {
  if (state.kind === "outside" && state.mine) return "agentBring";
  return state.kind === "both" && shared === 1 ? "agentKeepFile" : null;
};

interface Sides {
  readonly found: Compared;
  readonly inTisty: string;
  readonly inFile: string;
}

function sides(path: string, { act, redraw }: With, whole: { text: string | null }) {
  const tab = (press: () => void) => made("button", { type: "button", onclick: press });
  const reads = latest(act.fileOf, (text) => {
    whole.text = text ?? whole.text;
    redraw();
  });
  const differs = tab(() => {
    whole.text = null;
    redraw();
  });
  const all = tab(() => void reads(path));
  const unseen = made("p");
  const lines = comparing();
  const text = made("pre", { className: "scroller" });
  const tabs = made("div", { className: "tabs" }, differs, all);
  const one = made("div", { className: "sides" });
  return ({ found, inTisty: gone, inFile: came }: Sides, { t }: Speech): HTMLElement => {
    say(differs, t("agentChoiceDiff"));
    say(all, t("agentChoiceWhole"));
    differs.ariaPressed = String(whole.text === null);
    all.ariaPressed = String(whole.text !== null);
    say(unseen, found.unseen ?? "");
    say(text, whole.text ?? "");
    const compares = found.unseen ? unseen : lines(found.lines, gone, came);
    place(one, [tabs, whole.text === null ? compares : text]);
    return one;
  };
}

const NOTHING: Compared = { lines: [], cut: false, unseen: null };

export function outside({ path }: AgentPlace, tools: With) {
  const { act } = tools;
  let since: string | undefined;
  const whole: { text: string | null } = { text: null };
  const brings = button("action", () => void act.bringIn(path), "download");
  const overwrites = button("action", () => void act.overwrite(path), "upload");
  const see = button("action", () => (fold.open ? fold.close() : fold.show(true)), "view");
  const fold = tools.fold<true>(see.one);
  const shown = sometimes<[Sides, Speech], HTMLElement>(() => {
    const draw = sides(path, tools, whole);
    return ([told, words]) => draw(told, words);
  });
  const title = made("p", { className: "about" });
  const said = made("div");
  const buttons = made("div", { className: "actions" });
  const body = made("div");
  const one = made("div", { className: "notice", role: "alert" }, glyph("alert", 15), body);

  return (now: AgentPlace, { read, rights, busy, compared, words }: Now): HTMLElement => {
    const { doc } = read;
    const asked = compared(path);
    const found = asked?.answer ?? NOTHING;
    if (asked?.since !== since) whole.text = null;
    since = asked?.since;
    const { t, fill } = words;
    const isBoth = now.state.kind === "both";
    const isGone = now.state.kind === "outside" && now.state.gone;
    const differ = found.lines.filter((each) => each.side !== "same").length;
    const bring = rights.choose ? bringWord(now) : null;
    const isPartial = found.cut && reachesOthers(doc);
    const reach = bring && !isPartial ? reachOf(doc, path) : null;
    const wrote = doc.wrote ? inTisty(doc.wrote, words) : null;
    const file = inFile(now, words);
    say(title, t(titleOf(now)));
    readOnly(said, [
      line(fill("agentOutsideWhere", fileSaid(path))),
      ...(isBoth
        ? [made("ul", {}, ...[wrote, file].flatMap((side) => (side ? [made("li", {}, side)] : [])))]
        : []),
      ...(differ > 0 ? [line(fill("agentOutsideLines", String(differ)))] : []),
      ...(reach?.also ? [line(fill("agentBringAlso", reach.also))] : []),
      ...(reach?.waits ? [line(fill("agentBringWaits", reach.waits))] : []),
      ...(found.cut ? [line(t(bring && isPartial ? "agentBringCut" : "agentDiffCut"))] : []),
    ]);
    place(buttons, [
      bring && !isPartial ? brings.draw({ label: t(bring), disabled: busy }) : null,
      rights.choose && doc.kind !== "memory"
        ? overwrites.draw({ label: t("agentOverwrite"), disabled: busy })
        : null,
      rights.see && !isGone
        ? see.draw({
            label: t(fold.open ? "agentHideFile" : "agentSeeFile"),
            expanded: fold.open !== null,
          })
        : null,
    ]);
    const told: Sides = {
      found,
      inTisty: (isBoth && wrote) || t("agentsInTisty"),
      inFile: isBoth ? file : t("agentsInFile"),
    };
    place(body, [title, said, buttons, shown(fold.open && !isGone ? [told, words] : null)]);
    return one;
  };
}
