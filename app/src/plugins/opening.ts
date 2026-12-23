import type { CommandAsked, CopyAsked, DocWriteMethods, OpenAsked } from "tisty-api";
import { copied } from "../api/app";
import { pluginConfigure } from "../api/pluginKeeping";
import { pluginCall, pluginSees } from "../api/plugins";
import { BridgeRefusal, type Method, type Methods } from "./bridge";
import type { Hand } from "./gesture";
import { refusalOf } from "./methods";

export const OPEN_METHOD = "ui.open";
export const COPY_METHOD = "ui.copy";
export const LEAVE_METHOD = "ui.leave";
const MOVE = "docs.moveEntry" satisfies keyof DocWriteMethods;
const LONGEST_ID = 200;

// What the window found for an id: the read Rust judges it by, how to open it and, for a task or a document, its link.
export interface Found {
  readonly read: readonly [method: string, id: string];
  open(): void;
  address?(): Promise<string>;
}

type Finder = (asked: OpenAsked) => Found | undefined;

let finder: Finder | null = null;

export function setOpener(next: Finder | null) {
  finder = next;
}

const isId = (said: unknown): said is string =>
  typeof said === "string" && said.length > 0 && said.length <= LONGEST_ID;

export function askedOf(args: unknown): OpenAsked | undefined {
  if (typeof args !== "object" || args === null || Array.isArray(args)) return undefined;
  const { kind, task, doc, tag, file, folder, ...rest } = args as Record<string, unknown>;
  const named = [kind, task, doc, tag, file].filter((one) => one !== undefined);
  if (Object.keys(rest).length > 0 || named.length !== 1) return undefined;
  if (folder !== undefined && (file === undefined || typeof folder !== "boolean")) return undefined;
  if (kind === "settings") return { kind };
  if (isId(task)) return { task };
  if (isId(doc)) return { doc };
  if (isId(tag)) return { tag };
  if (isId(file)) return folder ? { file, folder } : { file };
  return undefined;
}

export function copyAskedOf(args: unknown): CopyAsked | undefined {
  const asked = askedOf(args);
  if (asked?.task !== undefined) return { task: asked.task };
  return asked?.doc !== undefined ? { doc: asked.doc } : undefined;
}

// Rust judges the reach, so a plugin opens only what it may already read.
const readable = (plugin: string, [method, id]: Found["read"]): Promise<boolean> =>
  pluginCall(plugin, method, { id }).then(
    () => true,
    () => false,
  );

const BUSY_TRIES = 30;
const BUSY_WAIT_MS = 200;

async function surelyReadable(plugin: string, [method, id]: Found["read"]): Promise<boolean> {
  for (let left = BUSY_TRIES; left > 0; left -= 1) {
    const why = await pluginCall(plugin, method, { id }).then(
      () => null,
      (error: unknown) => refusalOf(error).code,
    );
    if (why !== "busy") return why === null;
    await new Promise((done) => setTimeout(done, BUSY_WAIT_MS));
  }
  throw new BridgeRefusal("busy");
}

export async function withinReach(plugin: string, asked: CommandAsked): Promise<CommandAsked> {
  const { command, doc, task, folder, list, view } = asked;
  const seen = (at: "folder" | "list", id: string) =>
    pluginSees(at, id).then(
      ({ by }) => plugin in by,
      () => false,
    );
  const [seenDoc, seenTask, seenFolder, seenList] = await Promise.all([
    doc !== undefined && surelyReadable(plugin, ["docs.get", doc]),
    task !== undefined && surelyReadable(plugin, ["tasks.get", task]),
    folder !== undefined && seen("folder", folder),
    list !== undefined && seen("list", list),
  ]);
  return {
    command,
    ...(seenDoc && { doc }),
    ...(seenTask && { task }),
    ...(seenFolder && { folder }),
    ...(seenList && { list }),
    ...(view !== undefined && { view }),
  };
}

const nameOf = ([method, id]: Found["read"]): string => `${method} ${id}`;

// Where an entry went is named by Tisty in its answer, so a page may take the person there though it cannot read it.
export function wentBy(methods: Record<string, Method>): ReadonlySet<string> {
  const went = new Set<string>();
  const move = methods[MOVE];
  methods[MOVE] = {
    ...move,
    run: async (args, ...rest) => {
      const said = (await move.run(args, ...rest)) as DocWriteMethods[typeof MOVE]["value"];
      const { kind } = args as DocWriteMethods[typeof MOVE]["args"];
      went.add(nameOf([kind === "task" ? "tasks.get" : "docs.get", said.id]));
      return said;
    },
  };
  return went;
}

// The answer is the same whether or not the id exists, so opening tells a plugin nothing it could not read.
export function opens(
  plugin: string,
  allowed: () => boolean,
  hand: Hand,
  went?: ReadonlySet<string>,
): Methods {
  return {
    [OPEN_METHOD]: {
      permission: OPEN_METHOD,
      run: async (args) => {
        const asked = askedOf(args);
        if (!asked) throw new BridgeRefusal("invalid");
        if (asked.kind === "settings") {
          if (allowed() && (await hand.claim())?.() && allowed())
            await pluginConfigure(plugin).catch(() => undefined);
          return null;
        }
        const found = allowed() ? finder?.(asked) : undefined;
        const within =
          found && (went?.has(nameOf(found.read)) || (await readable(plugin, found.read)));
        if (within && allowed()) found.open();
        return null;
      },
    },
  };
}

// Only a link the plugin could already read, and only right after the person pressed something in its frame.
export function copies(plugin: string, allowed: () => boolean, hand: Hand): Methods {
  return {
    [COPY_METHOD]: {
      permission: COPY_METHOD,
      run: async (args) => {
        const asked = copyAskedOf(args);
        if (!asked) throw new BridgeRefusal("invalid");
        // Spent whether or not it could be read, which the plugin would learn otherwise.
        const found = (await hand.claim())?.() && allowed() ? finder?.(asked) : undefined;
        if (found?.address && (await readable(plugin, found.read)) && allowed())
          await copied(await found.address());
        return null;
      },
    },
  };
}

// The view asks to go back where the person came from, as Escape does in the window's own views.
export function leaves(leave: (() => void) | undefined, allowed: () => boolean): Methods {
  return {
    [LEAVE_METHOD]: {
      permission: "ui.views",
      run: async () => {
        if (allowed()) leave?.();
        return null;
      },
    },
  };
}
