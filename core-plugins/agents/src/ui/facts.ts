import type { AgentDoc, AgentPlace, AgentPlaceState, AgentWhom } from "tisty-api";
import { each, made, name, place, say } from "../../sdk/draw.ts";
import { readersOf, whomOf, wroteOf } from "../core/places.ts";
import { skillOf } from "../core/skill-head.ts";
import { stamped } from "../words/format.ts";
import type { Word } from "../words/index.ts";
import type { Now, With } from "./actions.ts";
import { hookFacts } from "./hook-facts.ts";
import { glyph, type Icon } from "./icons.ts";
import { keptCopies } from "./kept-copies.ts";
import { button, chips, fact, readOnly, sometimes } from "./parts.ts";
import { copiesSaid, formatOf, forWhom, noteOf, sizeOf, syncsOf } from "./saying/facts.ts";
import { fileSaid } from "./saying/places.ts";
import { costSaid, unseenSaid, usesSaid } from "./saying/skills.ts";
import { whomAsk } from "./whom-ask.ts";

type Pill = readonly [word: Word, tone: "green" | "amber" | "red" | "quiet", icon: Icon];

const STATE: Record<AgentPlaceState["kind"], Pill> = {
  synced: ["agentSynced", "green", "done"],
  pending: ["agentPending", "quiet", "refresh"],
  held: ["agentHeldPill", "amber", "pause"],
  unled: ["agentPaused", "amber", "pause"],
  unproven: ["agentUnproven", "amber", "alert"],
  outside: ["agentOutside", "amber", "alert"],
  both: ["agentBoth", "red", "alert"],
  off: ["agentPaused", "quiet", "pause"],
  "no-consent": ["agentNotAllowed", "quiet", "lock"],
  empty: ["agentNothing", "quiet", "alert"],
  linked: ["agentLinkedFile", "red", "alert"],
  broken: ["agentBroken", "red", "alert"],
  fronted: ["agentFronted", "quiet", "alert"],
  unreadable: ["agentUnreadable", "red", "alert"],
};

const MENU_BELOW = 4;

/** A button with only its icon, named for whoever does not see it. */
function small(icon: Icon, onclick: (one: HTMLButtonElement) => void) {
  const one = made("button", { type: "button", className: "small" }, glyph(icon, 13));
  one.onclick = () => onclick(one);
  return (label: string): HTMLButtonElement => {
    name(one, label);
    return one;
  };
}

/** The «See» beside how many copies there are of a file, and the copies once it is pressed. */
function seen(path: string, tools: With) {
  const see = button("link", () => (fold.open ? fold.close() : fold.show(true)));
  const fold = tools.fold<true>(see.one);
  const copies = sometimes<[AgentPlace, Now], HTMLElement>(() => {
    const draw = keptCopies(path, tools);
    return ([kept, now]) => draw(kept, now);
  });
  return (kept: AgentPlace, now: Now) => {
    const { rights, words } = now;
    const isOffered = kept.copies.length > 0 && rights.see;
    return {
      see: isOffered
        ? see.draw({ label: words.t("agentSee"), expanded: fold.open !== null })
        : null,
      copies: copies(fold.open && [kept, now]),
    };
  };
}

/** One folder a skill is written in. */
function folder({ path }: AgentPlace, tools: With) {
  const { act } = tools;
  const at = made("code", { title: fileSaid(path) });
  const pill = made("span");
  const copyPath = small("copy", () => act.copyPath(path));
  const more = small("more", (one) => {
    const { left, bottom } = one.getBoundingClientRect();
    act.openMenu(path, left, bottom + MENU_BELOW);
  });
  more("").ariaHasPopup = "menu";
  const head = made("dt");
  const readers = made("div", { className: "chips" });
  const said = made("span");
  const told = made("p");
  const body = made("dd");
  const one = made("div", { className: "folder" }, head, body);
  const copies = seen(path, tools);

  return (now: AgentPlace, all: Now): HTMLElement => {
    const { read, rights, words } = all;
    const { doc } = read;
    const [word, tone, icon] = STATE[now.state.kind];
    const kept = copies(now, all);
    say(at, fileSaid(now.folder || path));
    pill.className = `pill ${tone}`;
    readOnly(pill, [glyph(icon, 12), words.t(word)]);
    place(head, [
      at,
      pill,
      rights.copy ? copyPath(words.t("agentCopyPath")) : null,
      doc.folderOff || now.state.kind === "no-consent" ? null : more(words.t("agentCopyMore")),
    ]);
    readOnly(readers, chips(now.readers.length > 0 ? now.readers : [now.name]));
    const facts = [
      now.readers.length > 1 && words.t("agentTogether"),
      sizeOf(doc, now, words)?.value,
      copiesSaid(now, words),
    ];
    say(said, facts.filter(Boolean).join(" · ") + (kept.see ? " · " : ""));
    place(told, [said, kept.see]);
    place(body, [readers, told, kept.copies]);
    return one;
  };
}

/** What is said of one file: where it is, how much it takes and its copies. */
function file({ path }: AgentPlace, tools: With) {
  const { act } = tools;
  const [atLabel, copiesLabel] = [made("dt"), made("dt")];
  const at = made("code", { title: fileSaid(path) }, fileSaid(path));
  const copyPath = small("copy", () => act.copyPath(path));
  const row = made("span", { className: "path" });
  const note = made("small");
  const where = made("dd");
  const said = made("span");
  const many = made("dd");
  const size = fact();
  const listLabel = made("dt", { className: "unseen" });
  const list = made("dd");
  const listed = made("div", {}, listLabel, list);
  const atRow = made("div", { className: "fact running" }, atLabel, where);
  const copiesRow = made("div", { className: "fact running" }, copiesLabel, many);
  const copies = seen(path, tools);

  return (now: AgentPlace, all: Now): readonly (HTMLElement | null)[] => {
    const { read, rights, words } = all;
    const { doc } = read;
    const isOnly = doc.places.length === 1;
    const named = (alone: Word, one: Word) => (isOnly ? words.t(alone) : words.fill(one, now.name));
    const about = noteOf(doc, now, words);
    const weight = sizeOf(doc, now, words);
    const kept = copies(now, all);
    say(atLabel, named("agentFileAt", "agentFileAtFor"));
    place(row, [at, rights.copy ? copyPath(words.t("agentCopyPath")) : null]);
    say(note, about ?? "");
    place(where, [row, about ? note : null]);
    say(copiesLabel, named("agentFileBackups", "agentFileBackupsFor"));
    say(said, copiesSaid(now, words) + (kept.see ? " · " : ""));
    place(many, [said, kept.see]);
    say(listLabel, words.t("agentFileBackups"));
    place(list, [kept.copies]);
    return [
      atRow,
      weight && size({ label: named("agentFileSize", "agentFileSizeFor"), ...weight }),
      copiesRow,
      kept.copies && listed,
    ];
  };
}

/** Whom a skill is for, who does not get it, and each folder it is written in. */
function skillRows(tools: With) {
  const whom = fact();
  const change = button("link", () => (fold.open ? fold.close() : fold.show(from)));
  const giveAll = button("link", () => fold.show("global"));
  const fold = tools.fold<AgentWhom>(change.one, tools.act.choose);
  let from: AgentWhom = "global";
  const ask = sometimes<[AgentWhom, Now], HTMLElement>(() => {
    const draw = whomAsk(tools, fold);
    return ([picked, now]) => draw(picked, now);
  });
  const [missed, unasked, absent] = [fact(), fact(), fact()];
  const folders = each(
    ({ path }: AgentPlace) => path,
    (one) => folder(one, tools),
  );
  return (now: Now): readonly (HTMLElement | null)[] => {
    const { read, rights, busy, words } = now;
    const { doc } = read;
    from = whomOf(doc.level);
    const isMovable = rights.write && doc.here !== "other-computer";
    const picked = isMovable ? fold.open : null;
    const listed = (draw: typeof missed, word: Word, names: readonly string[], tone?: "amber") =>
      names.length > 0 ? draw({ label: words.t(word), value: names.join(", "), tone }) : null;
    return [
      whom(
        { label: words.t("agentForWhom"), value: forWhom(doc, words), opened: picked !== null },
        isMovable
          ? change.draw({ label: words.t("skillChangeWhom"), expanded: picked !== null })
          : null,
        isMovable && from !== "global" && picked === null
          ? giveAll.draw({ label: words.t("skillGiveAll"), disabled: busy })
          : null,
      ),
      ask(picked && [picked, now]),
      listed(missed, "agentMissed", doc.missed, "amber"),
      listed(unasked, "agentUnasked", doc.unasked),
      listed(absent, "agentAbsent", doc.absent),
      ...folders(doc.places, now),
    ];
  };
}

/** Whether a skill is on this computer, how much it is used and what it costs. */
function skillFoot({ act }: With) {
  const [here, use, cost] = [fact(), fact(), fact()];
  const leave = button("link", () => void act.takeOutHere());
  const unseen = made("span", { className: "unread" });
  return ({ read, rights, busy, words }: Now): readonly (HTMLElement | null)[] => {
    const { doc, body, meter } = read;
    const used = skillOf(doc, body) && doc.here !== "other-computer" ? meter : undefined;
    const without = used && unseenSaid(used, words);
    say(unseen, without ?? "");
    return [
      doc.here === "applied" && rights.write
        ? here(
            { label: words.t("agentHookSeatHere"), value: words.t("agentSkillApplied") },
            leave.draw({ label: words.t("agentSkillLeave"), disabled: busy }),
          )
        : null,
      used
        ? use(
            { label: words.t("skillUseLabel"), value: usesSaid(used, words) },
            without ? unseen : null,
          )
        : null,
      used ? cost({ label: words.t("skillCostLabel"), value: costSaid(used, words) }) : null,
    ];
  };
}

/** Who reads a rule, a hook or what is remembered, and each file it is written in. */
function fileRows(tools: With) {
  const [missed, readers] = [fact(), fact()];
  const files = each(
    ({ path }: AgentPlace) => path,
    (one) => file(one, tools),
  );
  return (now: Now): readonly (HTMLElement | null)[] => {
    const { doc } = now.read;
    const { t } = now.words;
    const nobody = t("agentFileNobody");
    return [
      doc.missed.length > 0
        ? missed({ label: t("agentMissed"), value: doc.missed.join(", "), tone: "amber" })
        : null,
      doc.kind === "hook"
        ? null
        : readers({
            label: t("agentFileReads"),
            value: readersOf(doc.places).join(", ") || nobody,
          }),
      ...files(doc.places, now).flat(),
    ];
  };
}

/** All that is said of the document; `goesOn` when Tisty's own rows lie right above, in the same box. */
export function facts(tools: With) {
  const one = made("dl");
  const [asSkill, afterSkill, asFiles] = [skillRows(tools), skillFoot(tools), fileRows(tools)];
  const asHook = hookFacts(tools);
  const [format, wrote, syncs] = [fact(), fact(), fact()];
  const own = each(
    ({ name }: AgentDoc["own"]["fields"][number]) => name,
    () => {
      const draw = fact();
      return ({ name: label, value }) => draw({ label, value, small: true });
    },
  );
  const raw = made("pre");

  return (now: Now, goesOn: boolean): HTMLElement => {
    const { read, words } = now;
    const { doc, body } = read;
    const isSkill = doc.kind === "skill";
    const isHook = doc.kind === "hook";
    const wroteAt = wroteOf(doc.places);
    one.ariaLabel = words.t("agentFileTitle");
    one.className = goesOn ? "goes-on" : "";
    say(raw, doc.own.raw ?? "");
    place(one, [
      ...(isSkill ? asSkill(now) : asFiles(now)),
      format({ label: words.t("agentFileFormat"), value: formatOf(doc, body, words) }),
      wroteAt ? wrote({ label: words.t("agentFileWrote"), value: stamped(words, wroteAt) }) : null,
      isHook ? null : syncs({ label: words.t("agentFileSyncs"), value: syncsOf(doc, words) }),
      ...own(doc.own.fields),
      doc.own.raw === null ? null : raw,
      ...(isSkill ? afterSkill(now) : []),
      ...(isHook ? asHook(now) : []),
    ]);
    return one;
  };
}
