import type { HookEvent, HookLook, HookPlace, HookState } from "tisty-api";

export type Distro = Pick<HookLook["distros"][number], "id" | "name">;

const onTools = (event: HookEvent): boolean => event === "before-tool" || event === "after-tool";

export const registrable = (state: HookState): boolean =>
  state === "registered" || state === "waiting" || state === "changed";

export const runs = (state: HookState): boolean => state === "registered" || state === "changed";

const strayed = (one: HookPlace): boolean => one.state === "missing" || one.state === "astray";

export const mends = (look: HookLook): boolean =>
  look.state === "registered" && (!look.kept || look.places.some(strayed));

export const asks = (look: HookLook): boolean =>
  look.state === "waiting" || look.state === "changed" || mends(look);

export const SHORT_ON_EVERY_TOOL = 5;

export const isShort = ({ event, tools, timeoutSeconds }: HookLook): boolean =>
  onTools(event) && tools === "any" && timeoutSeconds < SHORT_ON_EVERY_TOOL;
