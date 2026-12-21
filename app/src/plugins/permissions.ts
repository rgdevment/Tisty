import type { Lacks } from "tisty-api";
import { pluginStanding } from "../api/plugins";
import { BridgeRefusal, type Methods, ungranted, type Wiring } from "./bridge";
import { refusalOf } from "./methods";

export const CHECK_METHOD = "permissions.check";
const LONGEST = 1_000;

function asked(args: unknown): { method: string; path?: string } {
  const said = (args ?? {}) as { method?: unknown; path?: unknown };
  const { method, path } = said;
  const short = (one: unknown): one is string => typeof one === "string" && one.length <= LONGEST;
  if (!short(method) || (path !== undefined && !short(path))) throw new BridgeRefusal("invalid");
  return path === undefined ? { method } : { method, path };
}

export function asksStanding(
  plugin: string,
  { methods, grants, off }: Pick<Wiring, "methods" | "grants" | "off">,
): Methods {
  const inWindow = (method: string): Lacks | null => {
    if (!Object.prototype.hasOwnProperty.call(methods, method)) throw new BridgeRefusal("unknown");
    const { permission, free } = methods[method];
    return free || grants.has(permission) ? null : ungranted(permission, off);
  };
  return {
    [CHECK_METHOD]: {
      permission: CHECK_METHOD,
      free: true,
      run: async (args) => {
        const { method, path } = asked(args);
        if (method === CHECK_METHOD) return { lacks: null };
        const lacks = await pluginStanding(plugin, method, path).catch((error: unknown) => {
          const why = refusalOf(error);
          if (why.code === "unknown") return inWindow(method);
          throw why;
        },
        );
        return { lacks };
      },
    },
  };
}
