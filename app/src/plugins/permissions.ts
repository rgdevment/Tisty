import type { Lacks } from "tisty-api";
import {
  type FolderKept,
  openFilesSettings,
  pluginFoldersKept,
  pluginKnock,
  pluginStanding,
} from "../api/plugins";
import { askPerson, isAsked, oneAtATime, type PermissionAsked } from "./asking";
import { BridgeRefusal, type Methods, ungranted, type Waiting, type Wiring } from "./bridge";
import { openPlugins } from "./host";
import { answeredLacking, dropsLacking, follows, lookAgain, NOTIFICATIONS } from "./lacking";
import { refusalOf } from "./methods";

export const CHECK_METHOD = "permissions.check";
export const REQUEST_METHOD = "permissions.ask";
export const MOST_QUESTIONS = 5;
const LONGEST = 1_000;

type Asked = { method: string; path?: string };
type Wired = Pick<Wiring, "methods" | "grants" | "off" | "acting">;

const asked = new Map<string, Set<string>>();
let toPlugins: (() => void) | null = null;

export const forgetRequests = () => asked.clear();

export function setToPlugins(next: (() => void) | null) {
  toPlugins = next;
}

function read(args: unknown): Asked {
  const said = (args ?? {}) as { method?: unknown; path?: unknown };
  const { method, path } = said;
  const short = (one: unknown): one is string => typeof one === "string" && one.length <= LONGEST;
  if (!short(method) || (path !== undefined && !short(path))) throw new BridgeRefusal("invalid");
  return path === undefined ? { method } : { method, path };
}

async function standing(
  plugin: string,
  { methods, grants, off }: Wired,
  { method, path }: Asked,
): Promise<Lacks | null> {
  const inWindow = (): Lacks | null => {
    if (!Object.prototype.hasOwnProperty.call(methods, method)) throw new BridgeRefusal("unknown");
    const { permission, free } = methods[method];
    return free || grants.has(permission) ? null : ungranted(permission, off);
  };
  if (method === CHECK_METHOD || method === REQUEST_METHOD) return null;
  const now = await pluginStanding(plugin, method, path).catch((error: unknown) => {
    const why = refusalOf(error);
    if (why.code === "unknown") return inWindow();
    throw why;
  });
  follows(plugin, method, path, now);
  return now;
}

function act(plugin: string, lacks: Lacks, path?: string): Promise<void> {
  if (lacks.by === "person") return Promise.resolve(toPlugins?.());
  return lacks.ask === "now" ? pluginKnock(plugin, path) : openFilesSettings();
}

interface How {
  readonly method?: string;
  readonly path?: string;
  readonly signal?: AbortSignal;
  readonly waiting?: Waiting;
  readonly allowed?: () => boolean;
}

export async function requests(
  plugin: string,
  lacks: Lacks,
  { method, path, signal, waiting = (question) => question, allowed }: How = {},
): Promise<void> {
  if (lacks.by === "nowhere" || lacks.ask === "never") return;
  if (lacks.permission === NOTIFICATIONS) return;
  const folders: readonly FolderKept[] =
    lacks.by === "system"
      ? (await pluginFoldersKept(plugin, { method, path })).filter((one) => one.ask === lacks.ask)
      : [];
  if (lacks.by === "system" && folders.length === 0) {
    dropsLacking(plugin, lacks);
    return lookAgain();
  }
  const key = JSON.stringify([
    lacks.by,
    lacks.permission,
    lacks.ask,
    ...folders.map((one) => one.folder),
  ]);
  const all = asked.get(plugin) ?? new Set<string>();
  if (allowed && (all.has(key) || all.size >= MOST_QUESTIONS)) return;
  if (allowed && !allowed()) throw new BridgeRefusal("denied");
  const name = openPlugins().find((one) => one.id === plugin)?.name ?? plugin;
  const wanted: PermissionAsked = {
    kind: "permission",
    plugin: name,
    lacks,
    folders: folders.map((one) => one.folder),
  };
  const question = askPerson(wanted, () => act(plugin, lacks, path), signal);
  if (isAsked(wanted)) {
    asked.set(plugin, all.add(key));
    answeredLacking(plugin, lacks);
  }
  await waiting(question);
  void lookAgain();
}

export function asksPermissions(plugin: string, wired: Wired): Methods {
  return {
    [CHECK_METHOD]: {
      permission: CHECK_METHOD,
      free: true,
      run: async (args) => ({ lacks: await standing(plugin, wired, read(args)) }),
    },
    [REQUEST_METHOD]: {
      permission: REQUEST_METHOD,
      free: true,
      patient: true,
      run: (args, signal, waiting) =>
        oneAtATime(plugin, async () => {
          const wanted = read(args);
          const lacks = await standing(plugin, wired, wanted);
          if (!lacks || lacks.ask === "never") return { lacks };
          const allowed = () => wired.acting?.() ?? false;
          if (!allowed()) throw new BridgeRefusal("denied");
          await requests(plugin, lacks, { ...wanted, signal, waiting, allowed });
          return { lacks: await standing(plugin, wired, wanted) };
        }),
    },
  };
}
