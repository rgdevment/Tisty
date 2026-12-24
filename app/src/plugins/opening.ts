import type { CommandRunArgs, TistyMethods, UiCopyArgs } from "tisty-api";
import { copied } from "../api/app";
import { pluginConfigure } from "../api/pluginKeeping";
import { pluginCall, pluginCopy, pluginSees } from "../api/plugins";
import { argued } from "./argued";
import { BridgeRefusal, type Method, type Methods } from "./bridge";
import { type Hand, handless } from "./gesture";
import { refusalOf } from "./methods";
import { LONGEST_TEXT, painted, saidBy } from "./painting";
import { pictured } from "./pictures";

export const OPEN_METHOD = "ui.open";
export const COPY_METHOD = "ui.copy";
export const LEAVE_METHOD = "ui.leave";
const MOVE = "docs.moveEntry" satisfies keyof TistyMethods;
const LONGEST_ID = 200;

// What the window found for an id: the read Rust judges it by, how to open it and, for a task or a document, its link.
export interface Found {
  readonly read: readonly [method: string, id: string];
  open(): void;
  address?(): Promise<string>;
}

type Finder = (asked: Thing) => Found | undefined;

let finder: Finder | null = null;

export function setOpener(next: Finder | null) {
  finder = next;
}

const THINGS = ["task", "doc", "tag", "file"] as const;

export interface Thing {
  readonly kind: (typeof THINGS)[number];
  readonly id: string;
  readonly inFolder?: boolean;
}

const isId = (said: unknown): said is string =>
  typeof said === "string" && said.length > 0 && said.length <= LONGEST_ID;

export function askedOf(args: unknown): Thing | { readonly kind: "settings" } | undefined {
  if (typeof args !== "object" || args === null || Array.isArray(args)) return undefined;
  const { kind: said, id, inFolder, ...rest } = args as Record<string, unknown>;
  if (Object.keys(rest).length > 0) return undefined;
  if (said === "settings")
    return id === undefined && inFolder === undefined ? { kind: said } : undefined;
  const kind = THINGS.find((one) => one === said);
  if (!kind || !isId(id)) return undefined;
  if (inFolder === undefined) return { kind, id };
  return kind === "file" && typeof inFolder === "boolean" ? { kind, id, inFolder } : undefined;
}

const CONTENTS = ["text", "png"] as const;

const contentOf = (args: unknown): UiCopyArgs | undefined => {
  if (typeof args !== "object" || args === null) return undefined;
  const [[key, said] = [], ...rest] = Object.entries(args);
  const kind = CONTENTS.find((one) => one === key);
  if (!kind || rest.length > 0 || typeof said !== "string" || !said) return undefined;
  if (said.length > LONGEST_TEXT) throw new BridgeRefusal("too-big");
  return kind === "text" ? { text: said } : { png: said };
};

export function copyAskedOf(args: unknown): UiCopyArgs | undefined {
  const content = contentOf(args);
  if (content) return content;
  if (typeof args !== "object" || args === null) return undefined;
  const { task, doc, ...rest } = args as Record<string, unknown>;
  if (Object.keys(rest).length > 0 || (task === undefined) === (doc === undefined))
    return undefined;
  if (isId(task)) return { task };
  return isId(doc) ? { doc } : undefined;
}

// Rust judges the reach, so a plugin opens only what it may already read.
const readable = (plugin: string, [method, id]: Found["read"]): Promise<boolean> =>
  pluginCall(plugin, method, { id }).then(
    () => true,
    () => false,
  );

const sees = (plugin: string, at: "doc" | "folder" | "list", id: string): Promise<boolean> =>
  pluginSees(at, id).then(
    ({ by }) => plugin in by,
    () => false,
  );

// One within its reach may have no words to hand over: the window opens it and tells the person itself.
const openable = (plugin: string, [method, id]: Found["read"]): Promise<boolean> =>
  pluginCall(plugin, method, { id }).then(
    () => true,
    (error: unknown) => {
      const { code } = refusalOf(error);
      if (code === "too-big") return true;
      return code === "missing" && method === "docs.get" && sees(plugin, "doc", id);
    },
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

export async function withinReach(plugin: string, asked: CommandRunArgs): Promise<CommandRunArgs> {
  const { command, doc, task, folder, list, view, choice } = asked;
  const [seenDoc, seenTask, seenFolder, seenList] = await Promise.all([
    doc !== undefined && surelyReadable(plugin, ["docs.get", doc]),
    task !== undefined && surelyReadable(plugin, ["tasks.get", task]),
    folder !== undefined && sees(plugin, "folder", folder),
    list !== undefined && sees(plugin, "list", list),
  ]);
  return {
    command,
    ...(seenDoc && { doc }),
    ...(seenTask && { task }),
    ...(seenFolder && { folder }),
    ...(seenList && { list }),
    ...(view !== undefined && { view }),
    ...(choice !== undefined && { choice }),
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
      const said = (await move.run(args, ...rest)) as TistyMethods[typeof MOVE]["value"];
      const { kind } = args as TistyMethods[typeof MOVE]["args"];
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
        // A file leaves Tisty for an app of the computer, so only right after a press; read or not, it is spent.
        const pressed = asked.kind !== "file" || (await hand.claim())?.();
        const found = pressed && allowed() ? finder?.(asked) : undefined;
        const within =
          found && (went?.has(nameOf(found.read)) || (await openable(plugin, found.read)));
        if (within && allowed()) found.open();
        return null;
      },
    },
  };
}

const copiesContent = async (plugin: string, content: { text: string } | { png: string }) => {
  if ("text" in content) return pluginCopy(plugin, content);
  const svg = pictured({ svg: content.png }, Number.POSITIVE_INFINITY);
  if (!svg) throw new BridgeRefusal("invalid");
  return pluginCopy(plugin, { png: Array.from(await painted(svg, "image/png")) });
};

const linked = ({ task, doc }: UiCopyArgs): Thing[] => [
  ...(task === undefined ? [] : [{ kind: "task", id: task } as const]),
  ...(doc === undefined ? [] : [{ kind: "doc", id: doc } as const]),
];

// A link only of what the plugin could already read, and anything only right after the person pressed something in its frame.
export function copies(plugin: string, allowed: () => boolean, hand: Hand): Methods {
  return {
    [COPY_METHOD]: {
      permission: COPY_METHOD,
      run: async (args) => {
        const asked = copyAskedOf(args);
        if (!asked) throw new BridgeRefusal("invalid");
        // Spent whether or not it could be read, which the plugin would learn otherwise.
        const pressed = (await hand.claim())?.() && allowed();
        if (asked.text !== undefined || asked.png !== undefined) {
          if (!pressed) throw handless();
          await copiesContent(plugin, asked).catch((error: unknown) => {
            throw error instanceof BridgeRefusal ? error : saidBy(error);
          });
          return null;
        }
        const [thing] = linked(asked);
        const found = pressed && thing ? finder?.(thing) : undefined;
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
      run: async (args) => {
        argued(args, []);
        if (allowed()) leave?.();
        return null;
      },
    },
  };
}
