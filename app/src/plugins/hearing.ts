import { onTold } from "../api/events";
import type { OpenPlugin } from "../api/pluginOpened";
import { pluginsHear } from "../api/plugins";
import { PLUGINS } from "../featureFlags";
import type { Bridge } from "./bridge";
import { type EventKind, type Hall, kindsOf, openHall, UNSAID } from "./events";

type Unlisten = () => void;

let shared: Hall | null = null;

// One hall for the window: every plugin frame that hears joins it, and the core is heard once for all of them.
export function theHall(): Hall {
  shared ??= hearTheCore();
  return shared;
}

/**
 * Hears for a plugin whose page sleeps, awake or not: a page that heard for itself would miss what comes as it closes.
 * `ask` opens the page, if it is closed, and keeps it open until it answers.
 */
export function hearsFor(
  plugin: Pick<OpenPlugin, "id" | "hears">,
  ask: Bridge["call"],
  page: () => Bridge | undefined,
): () => void {
  const hears = kindsOf(plugin.hears);
  if (hears.size === 0) return () => {};
  const bridge = {
    call: ask,
    stopped: false,
    get heard() {
      return page()?.heard ?? false;
    },
  };
  return theHall().join(plugin.id, { plugin: plugin.id, bridge, hears });
}

// The core is heard only while some plugin hears a kind, and told which kinds, so it does nothing more until then.
export function hearTheCore(timeoutMs?: number): Hall {
  let stopping: Promise<Unlisten[]> | null = null;
  let latest: string[] = [];
  let sending: Promise<void> = Promise.resolve();
  const hall = openHall(timeoutMs, (kinds: ReadonlySet<EventKind>) => {
    if (!PLUGINS) return;
    latest = [...kinds];
    sending = sending.then(() => pluginsHear(latest)).catch(() => undefined);
    if (kinds.size && !stopping) {
      const coming: Promise<Unlisten[]> = heardFrom(hall).catch(() => {
        if (stopping === coming) stopping = null;
        return [];
      });
      stopping = coming;
    }
    if (!kinds.size && stopping) {
      const going = stopping;
      stopping = null;
      void going.then((all) => {
        for (const one of all) one();
      });
    }
  });
  return hall;
}

const heardFrom = (hall: Hall): Promise<Unlisten[]> =>
  Promise.all([
    onTold("saved", (said) => {
      const { kinds = [], tasks = {}, docs = [] } = said.payload ?? {};
      const reached = { tasks, docs: Object.fromEntries(docs.map((id) => [id, UNSAID])) };
      for (const kind of kinds)
        if (kind === "tasks" || kind === "docs") hall.tell(kind, reached[kind]);
    }),
    onTold("brain", () => hall.tell("links")),
    onTold("brought", () => hall.tell("sync")),
    onTold("agentsDoor", () => hall.tell("sync")),
    onTold("agentsTurned", () => hall.tell("sync")),
  ]);
