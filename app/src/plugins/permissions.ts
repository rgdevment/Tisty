import type { Lacks } from "tisty-api";
import { pluginStanding } from "../api/plugins";
import { BridgeRefusal, type Methods, ungranted, type Wiring } from "./bridge";
import { refused } from "./methods";

export const STATUS_METHOD = "permissions.status";
const LONGEST = 1_000;

function asked(args: unknown): { method: string; path?: string } {
  const said = (args ?? {}) as { method?: unknown; path?: unknown };
  const { method, path } = said;
  const short = (one: unknown): one is string => typeof one === "string" && one.length <= LONGEST;
  if (!short(method) || (path !== undefined && !short(path))) throw new BridgeRefusal("invalid");
  return path === undefined ? { method } : { method, path };
}

// The window knows its own methods and Rust all the rest. Rust speaks first, as it also knows the system; a method
// it has not heard of is the window's, whose only condition is the person's yes.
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
    [STATUS_METHOD]: {
      permission: STATUS_METHOD,
      free: true,
      run: async (args) => {
        const { method, path } = asked(args);
        if (method === STATUS_METHOD) return null;
        return pluginStanding(plugin, method, path).catch((error: unknown) =>
          error === "unknown" ? inWindow(method) : refused(error),
        );
      },
    },
  };
}
