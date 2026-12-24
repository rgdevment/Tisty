import type {
  HookEntry,
  HookEvent,
  HookLook,
  HookPlace,
  HookState,
  HookTools,
  HookTried,
} from "tisty-api";
import { hookAgentNamed } from "./assistants";
import { fill, t, type Word } from "./locales";
import { placeSaid } from "./places";

export const TOOLS_WORD: Record<HookTools, Word> = {
  any: "agentHookToolsAny",
  shell: "agentHookToolsShell",
  write: "agentHookToolsWrite",
  mcp: "agentHookToolsMcp",
};

export const onTools = (event: HookEvent): boolean =>
  event === "before-tool" || event === "after-tool";

export const STATE_WORD: Record<HookState, Word> = {
  registered: "agentHookRegistered",
  waiting: "agentHookWaiting",
  changed: "agentHookChanged",
  "not-agreed": "agentHookNotAgreed",
  "placed-by-agent": "agentHookNotAgreed",
  elsewhere: "agentHookElsewhere",
  away: "agentHookAway",
};

export const DISTRO_WORD: Record<HookLook["distros"][number]["state"], Word> = {
  registered: "agentHookRegistered",
  waiting: "agentHookDistroWaiting",
  changed: "agentHookChanged",
};

const STANDS_WORD: Record<HookPlace["state"], Word> = {
  there: "agentHookAgentOk",
  missing: "agentHookAgentMissing",
  astray: "agentHookAgentAstray",
  apart: "agentHookAgentApart",
  unread: "agentHookAgentUnread",
  puzzling: "agentHookAgentPuzzling",
  linked: "agentHookAgentLinked",
  "no-moment": "agentHookAgentNoMoment",
  "not-installed": "agentHookAgentNotInstalled",
};

export const standsSaid = ({ state, sought }: HookPlace): string =>
  state === "not-installed" && sought
    ? fill("agentHookAgentNotFound", sought)
    : t(STANDS_WORD[state]);

export const registrable = (state: HookState): boolean =>
  state === "registered" || state === "waiting" || state === "changed";

export const runs = (state: HookState): boolean => state === "registered" || state === "changed";

const strayed = (one: HookPlace): boolean => one.state === "missing" || one.state === "astray";

export const mends = (look: HookLook): boolean =>
  look.state === "registered" && (!look.kept || look.places.some(strayed));

export const asks = (look: HookLook): boolean =>
  look.state === "waiting" || look.state === "changed" || mends(look);

const SHORT_ON_EVERY_TOOL = 5;

export const warningsOf = (look: HookLook): string[] => [
  ...(look.state === "registered" && !look.kept ? [t("agentHookScriptGone")] : []),
  ...(onTools(look.event) && look.tools === "any" && look.timeoutSeconds < SHORT_ON_EVERY_TOOL
    ? [fill("agentHookShortOnEveryTool", String(SHORT_ON_EVERY_TOOL))]
    : []),
  ...(look.needs ? [fill("agentHookNoInterpreter", look.needs)] : []),
];

const endedSaid = (code: number | null, event: HookEvent): string => {
  const said = String(code ?? "?");
  if (event === "stop")
    return code === 2 ? t("agentHookTriedHandBack") : fill("agentHookTriedEnds", said);
  return event === "before-tool" && code === 2
    ? t("agentHookTriedBlock")
    : fill("agentHookTriedPass", said);
};

export type Distro = Pick<HookLook["distros"][number], "id" | "name">;

export const triedSaid = (tried: HookTried, event: HookEvent, distro?: Distro): string => {
  if (tried.needs)
    return distro
      ? fill("agentHookTriedMissingWsl", tried.needs, distro.name)
      : fill("agentHookTriedMissing", tried.needs);
  return tried.timedOut ? t("agentHookTriedLate") : endedSaid(tried.code, event);
};

const ORIGINAL_WORD: Readonly<Record<HookEntry["state"], Word | null>> = {
  waiting: null,
  offer: "agentHookOriginalTwice",
  taken: "agentHookOriginalTaken",
  "put-back": "agentHookOriginalTaken",
  "script-changed": "agentOriginalScript",
  speaks: "agentHookOriginalSpeaks",
  beside: "agentHookOriginalBeside",
  changed: "agentHookOriginalChangedSince",
  twice: "agentHookOriginalMany",
  "other-moment": "agentHookOriginalOtherMoment",
  link: "agentHookOriginalLinked",
};

export const originalSaid = ({ agent, path, state }: HookEntry): string | null => {
  const word = ORIGINAL_WORD[state];
  return word ? fill(word, hookAgentNamed(agent), placeSaid(path)) : null;
};
