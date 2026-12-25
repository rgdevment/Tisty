import { useEffect, useState } from "react";
import { PLUGINS } from "../featureFlags";
import { pluginViewKey, useHidden } from "../hiding";
import { BRAINSTY_PLUGIN } from "../officialPlugins";
import { BRAIN_PLUGIN, drawsTheBrain, useHosted } from "./host";
import { useWent } from "./went";

// Past it, the plugins are taken for late and Tisty draws the brain itself.
export const PLUGINS_WITHIN_MS = 5_000;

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

export type BrainDrawer = "plugin" | "native" | "waiting" | "gone";

// Opened as Tisty starts, the brain waits to know who draws it, and one drawn already is never changed for the other.
export function useBrainDrawer(open: boolean): BrainDrawer {
  const { plugins, loaded } = useHosted();
  const went = useWent(BRAIN_PLUGIN);
  const [late, setLate] = useState(false);
  const waits = PLUGINS && open && !loaded;
  useEffect(() => {
    if (!open) setLate(false);
  }, [open]);
  useEffect(() => {
    if (!waits) return;
    const timer = setTimeout(() => setLate(true), PLUGINS_WITHIN_MS);
    return () => clearTimeout(timer);
  }, [waits]);
  if (went && !drawsTheBrain(plugins)) return "gone";
  if (late) return "native";
  if (drawsTheBrain(plugins)) return "plugin";
  return waits ? "waiting" : "native";
}

export function useNativeBrain(): boolean {
  const { plugins, loaded } = useHosted();
  const went = useWent(BRAIN_PLUGIN);
  const hidden = useHidden().some((key) => key.startsWith(pluginViewKey(BRAIN_PLUGIN, "")));
  const mayStillBeThePlugins = PLUGINS && !loaded && hidden;
  return BRAINSTY_PLUGIN && !went && !drawsTheBrain(plugins) && !mayStillBeThePlugins;
}
