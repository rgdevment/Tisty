// Written by scripts/plugin-kit.mjs from the contract of the plugin API: do not edit.

// Past the turn a call may wait for and the time Tisty then takes to do it.
const LATEST_ANSWER_MS = 35_000;

// Tisty answers these once the person has, or once they are written: given up on, a yes is lost or a write is sent twice.
// By area, since a whole name in quotes counts as a call the plugin makes.
const NEVER_LATE: Readonly<Record<string, readonly string[]>> = {
  agents: [
    "addLead",
    "copyRule",
    "createHook",
    "createRule",
    "createSkill",
    "keep",
    "moveSkill",
    "openImport",
    "runHook",
    "setHere",
    "setHook",
    "setHookEntry",
  ],
  docs: [
    "addEntry",
    "append",
    "create",
    "moveEntry",
    "unflag",
    "update",
  ],
  linked: [
    "ask",
    "propose",
    "resolve",
  ],
  permissions: [
    "ask",
  ],
  processes: [
    "run",
  ],
  store: [
    "delete",
    "set",
  ],
  tasks: [
    "addNote",
    "create",
    "update",
    "updateSteps",
  ],
  ui: [
    "save",
  ],
};

/** How long to wait for what `method` answers, or null for as long as it takes. */
export const patienceFor = (method: string): number | null => {
  const [area = "", call = ""] = method.split(".");
  return NEVER_LATE[area]?.includes(call) ? null : LATEST_ANSWER_MS;
};
