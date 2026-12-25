import type { HookEvent, HookLook, HookPlace, HookState } from "tisty-api";

export type Distro = Pick<HookLook["distros"][number], "id" | "name">;

const onTools = (event: HookEvent): boolean => event === "before-tool" || event === "after-tool";

export const registrable = (state: HookState): boolean =>
  state === "registered" || state === "waiting" || state === "changed";

export const runs = (state: HookState): boolean => state === "registered" || state === "changed";

const strayed = (one: HookPlace): boolean => one.state === "missing" || one.state === "astray";

const isAbsent = (one: HookPlace): boolean =>
  one.state === "not-installed" || one.state === "no-moment";

/** Whether no assistant of a hook is on this computer to run it; one Tisty no longer finds is not even listed. */
export const runsNowhere = ({ places }: HookLook): boolean => places.every(isAbsent);

/** Where a registered hook does not run as registered: the assistants that are here, or all of them if none is. */
export const missedBy = (look: HookLook): readonly HookPlace[] => {
  if (!runs(look.state)) return [];
  if (runsNowhere(look)) return look.places;
  return look.places.filter((one) => one.state !== "there" && !isAbsent(one));
};

export const mends = (look: HookLook): boolean =>
  look.state === "registered" && (!look.kept || look.places.some(strayed));

/** Whether registering it may still mend something: always while some assistant does not run it. */
export const asks = (look: HookLook): boolean =>
  look.state === "waiting" ||
  look.state === "changed" ||
  mends(look) ||
  (runs(look.state) && runsNowhere(look)) ||
  missedBy(look).length > 0;

export const SHORT_ON_EVERY_TOOL = 5;

export const isShort = ({ event, tools, timeoutSeconds }: HookLook): boolean =>
  onTools(event) && tools === "any" && timeoutSeconds < SHORT_ON_EVERY_TOOL;
