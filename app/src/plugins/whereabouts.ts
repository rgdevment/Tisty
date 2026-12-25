import { useEffect, useState } from "react";
import { type Kept, pluginConfigure, pluginKept, pluginTurnOn } from "../api/pluginKeeping";
import type { OpenPlugin } from "../api/pluginOpened";
import { pluginsRun } from "../api/plugins";
import { pluginViewKey, useHidden } from "../hiding";
import { fill, t, type Word } from "../locales";
import { makesDiagrams } from "./handed";
import { reopened } from "./health";
import { BRAIN_PLUGIN, DIAGRAMS_PLUGIN, hostedNow, openPlugins, useHosted } from "./host";
import { lackedBy, shutFor, stoppedNow, troubleOf, turnedOffNow } from "./keeping";
import { hasWent, type Official, useAllWent, useWent, wentNow } from "./went";

// A wait this short is over before it is worth a word.
export const QUIET_WAIT_MS = 300;

// Told once for the whole opening, so what waits does not start its silence anew when another part takes over.
export function useQuiet(open: boolean): boolean {
  const [quiet, setQuiet] = useState(true);
  useEffect(() => {
    if (!open) return setQuiet(true);
    const timer = setTimeout(() => setQuiet(false), QUIET_WAIT_MS);
    return () => clearTimeout(timer);
  }, [open]);
  return quiet;
}

/**
 * Where one of Tisty's own plugins stands: `shut` is one the person wants and that does not run, which they are told
 * with a way back; `gone` is one they turned off or removed, and nothing of it is shown.
 */
export type Whereabouts = "open" | "opening" | "shut" | "gone";

export const whereaboutsOf = (
  id: Official,
  { plugins, loaded }: { readonly plugins: readonly OpenPlugin[]; readonly loaded: boolean },
  went: boolean,
): Whereabouts => {
  if (plugins.some((one) => one.id === id)) return "open";
  if (went) return "gone";
  return loaded ? "shut" : "opening";
};

/** Whether what it would draw waits for it, and Tisty says so in its place. */
export const standsIn = (at: Whereabouts): boolean => at === "opening" || at === "shut";

export const useWhereabouts = (id: Official): Whereabouts => {
  const hosted = useHosted();
  return whereaboutsOf(id, hosted, useWent(id));
};

export const whereaboutsNow = (id: Official): Whereabouts =>
  whereaboutsOf(id, hostedNow(), hasWent(id));

/** Where whoever makes a diagram stands: any plugin will do, and with none open it is Tisty's own that is missed. */
export const diagramsAt = (hosted = hostedNow(), went = wentNow()): Whereabouts =>
  makesDiagrams(hosted.plugins)
    ? "open"
    : whereaboutsOf(DIAGRAMS_PLUGIN, hosted, went.includes(DIAGRAMS_PLUGIN));

export const useDiagramsAt = (): Whereabouts => diagramsAt(useHosted(), useAllWent());

/** Whether the sidebar keeps a row for Brainsty of its own: while it opens or is shut, since its plugin brings none then. */
export const useBrainRow = (): boolean => {
  const at = useWhereabouts(BRAIN_PLUGIN);
  const hidden = useHidden().some((key) => key.startsWith(pluginViewKey(BRAIN_PLUGIN, "")));
  return !hidden && (at === "opening" || at === "shut");
};

export interface WayBack {
  readonly label: string;
  readonly go: () => Promise<unknown>;
}

export const wayBack = (plugin: string, { row, paused }: Kept): WayBack => {
  if (stoppedNow(row, paused) || turnedOffNow(row, paused))
    return { label: t("pluginTurnOn"), go: () => pluginTurnOn(plugin).then(reopened) };
  const [lacked] = paused ? [] : lackedBy(row);
  return lacked
    ? { label: t("pluginLacksAsk"), go: () => pluginConfigure(plugin, lacked.id) }
    : { label: t("pluginConfigure"), go: () => pluginConfigure(plugin) };
};

export const CALLED = {
  agents: "welcomePluginAgents",
  brainsty: "welcomePluginBrain",
  diagrams: "welcomePluginDiagrams",
  diary: "welcomePluginDiary",
  ideas: "welcomePluginIdeas",
} as const satisfies Record<Official, Word>;

export interface Shutting {
  /** What its settings call it, once they are read. */
  readonly name?: string;
  readonly whys: readonly string[];
  /** None where no plugin runs on this computer. */
  readonly back: WayBack | null;
}

/** Opens it once more for whoever waits for it, but never one the person turned off. */
export const backAgain = async (plugin: string): Promise<void> => {
  const kept = await pluginKept(plugin).catch(() => null);
  if (kept && stoppedNow(kept.row, kept.paused)) await pluginTurnOn(plugin);
  await reopened();
};

const again = (): WayBack => ({ label: t("tryAgain"), go: reopened });

const shuttingOf = async (plugin: Official): Promise<Shutting> => {
  if ((await pluginsRun().catch(() => true)) === false)
    return { whys: [t("pluginNoUnsupported")], back: null };
  const kept = await pluginKept(plugin).catch(() => null);
  const whys = kept ? shutFor(kept.row, kept.paused).map(({ why }) => why) : [];
  return {
    name: kept?.row.name,
    whys: whys.length > 0 ? whys : [t("pluginNotRead")],
    back: kept && whys.length > 0 ? wayBack(plugin, kept) : again(),
  };
};

/** Tries to have it open for something the person asked of it: null once it is, or why it is not. */
export const openedOrWhy = async (plugin: Official): Promise<string | null> => {
  await backAgain(plugin).catch(() => undefined);
  if (whereaboutsNow(plugin) === "open") return null;
  const { name = t(CALLED[plugin]), whys } = await shuttingOf(plugin);
  return [`${fill("pluginNotOpen", name)}.`, ...whys].join(" ");
};

/** The same for a diagram, which any plugin that opened meanwhile may make. */
export const diagramsOpenedOrWhy = async (): Promise<string | null> => {
  const why = await openedOrWhy(DIAGRAMS_PLUGIN);
  return makesDiagrams(openPlugins()) ? null : why;
};

/** Why it is shut and how to have it back, read anew each time the list of open plugins changes. */
export function useShutting(plugin: Official): Shutting | null {
  const { plugins } = useHosted();
  const [found, setFound] = useState<Shutting | null>(null);
  useEffect(() => {
    let here = true;
    void shuttingOf(plugin).then((shutting) => {
      if (here) setFound(shutting);
    });
    return () => {
      here = false;
    };
  }, [plugin, plugins]);
  return found;
}

/** The button of a way back: busy while it goes, and what went wrong once it fails. */
export function useGoingBack() {
  const [trouble, setTrouble] = useState<string | null>(null);
  const [going, setGoing] = useState(false);
  const goes = (go: WayBack["go"]) => {
    setTrouble(null);
    setGoing(true);
    go()
      .catch((why) => setTrouble(troubleOf(why)))
      .finally(() => setGoing(false));
  };
  return { trouble, going, goes };
}
