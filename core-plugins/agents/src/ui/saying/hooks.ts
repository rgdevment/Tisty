import type {
  HookEntry,
  HookEvent,
  HookLook,
  HookOverrideWhy,
  HookPlace,
  HookState,
  HookTools,
  HookTried,
} from "tisty-api";
import { hookAgentNamed } from "../../core/assistants.ts";
import { type Distro, isShort, SHORT_ON_EVERY_TOOL } from "../../core/hook-rules.ts";
import type { Speech, Word } from "../../words/index.ts";
import { placeSaid } from "./places.ts";

const TOOLS_WORD: Record<HookTools, Word> = {
  any: "agentHookToolsAny",
  shell: "agentHookToolsShell",
  write: "agentHookToolsWrite",
  mcp: "agentHookToolsMcp",
};

/** A family of tools by its name, or as it comes when Tisty has added another. */
export const toolsNamed = (family: string | undefined, { t }: Speech): string =>
  family && family in TOOLS_WORD ? t(TOOLS_WORD[family as HookTools]) : (family ?? "");

const STATE_WORD: Record<HookState, Word> = {
  registered: "agentHookRegistered",
  waiting: "agentHookWaiting",
  changed: "agentHookChanged",
  "not-agreed": "agentHookNotAgreed",
  "placed-by-agent": "agentHookNotAgreed",
  elsewhere: "agentHookElsewhere",
  away: "agentHookAway",
};

/** How it stands on this computer, never as registered where no assistant runs it. */
export function seatSaid(
  { state, places }: HookLook,
  missed: readonly HookPlace[],
  { t, fill }: Speech,
): string {
  if (state !== "registered") return t(STATE_WORD[state]);
  if (!places.some((one) => one.state === "there")) return t("agentHookWaiting");
  return missed.length > 0
    ? fill("agentHookRegisteredBut", missed.map((one) => one.name).join(", "))
    : t("agentHookRegistered");
}

export const DISTRO_WORD: Record<HookLook["distros"][number]["state"], Word> = {
  registered: "agentHookDistroRegistered",
  waiting: "agentHookDistroWaiting",
  changed: "agentHookChanged",
};

const STANDS_WORD: Record<HookPlace["state"], Word> = {
  there: "agentHookAgentOk",
  missing: "agentHookAgentMissing",
  astray: "agentHookAgentAstray",
  apart: "agentHookAgentApart",
  "would-override": "agentHookAgentApart",
  unread: "agentHookAgentUnread",
  puzzling: "agentHookAgentPuzzling",
  linked: "agentHookAgentLinked",
  "no-moment": "agentHookAgentNoMoment",
  "not-installed": "agentHookAgentNotInstalled",
};

const OVERRIDE_WORD: Record<HookOverrideWhy, Word> = {
  settings: "hooksShadowSettings",
  legacy: "hooksShadowLegacy",
  emptied: "hooksShadowEmptied",
};

export function standsSaid(
  { state, sought, wouldOverride }: HookPlace,
  { t, fill }: Speech,
): string {
  if (wouldOverride) return fill(OVERRIDE_WORD[wouldOverride.why], wouldOverride.event ?? "");
  return state === "not-installed" && sought
    ? fill("agentHookAgentNotFound", sought)
    : t(STANDS_WORD[state]);
}

export const warningsOf = (look: HookLook, { t, fill }: Speech): string[] => [
  ...(look.doorOpen ? [] : [t("agentHookDoorShut")]),
  ...(look.state === "registered" && !look.kept ? [t("agentHookScriptGone")] : []),
  ...(isShort(look) ? [fill("agentHookShortOnEveryTool", String(SHORT_ON_EVERY_TOOL))] : []),
  ...(look.needs ? [fill("agentHookNoInterpreter", look.needs)] : []),
];

function endedSaid(code: number | null, event: HookEvent, { t, fill }: Speech): string {
  const said = String(code ?? "?");
  if (event === "stop")
    return code === 2 ? t("agentHookTriedHandBack") : fill("agentHookTriedEnds", said);
  return event === "before-tool" && code === 2
    ? t("agentHookTriedBlock")
    : fill("agentHookTriedPass", said);
}

export function triedSaid(
  { needs, timedOut, code }: HookTried,
  event: HookEvent,
  distro: Distro | undefined,
  words: Speech,
): string {
  if (needs && distro) return words.fill("agentHookTriedMissingWsl", needs, distro.name);
  if (needs) return words.fill("agentHookTriedMissing", needs);
  return timedOut ? words.t("agentHookTriedLate") : endedSaid(code, event, words);
}

const ORIGINAL_WORD: Readonly<Record<HookEntry["state"], Word | null>> = {
  waiting: null,
  offer: "agentHookOriginalTwice",
  taken: "agentHookOriginalTaken",
  "left-out": "agentHookOriginalTaken",
  "script-changed": "agentOriginalScript",
  speaks: "agentHookOriginalSpeaks",
  beside: "agentHookOriginalBeside",
  changed: "agentHookOriginalChangedSince",
  twice: "agentHookOriginalMany",
  "other-moment": "agentHookOriginalOtherMoment",
  link: "agentHookOriginalLinked",
};

export function originalSaid({ agent, path, state }: HookEntry, { fill }: Speech): string | null {
  const word = ORIGINAL_WORD[state];
  return word ? fill(word, hookAgentNamed(agent), placeSaid(path)) : null;
}
