import { useEffect, useState } from "react";
import { onTold } from "../api/events";
import { type PluginRun, pluginRuns } from "../api/plugins";

// The scripts running now, as Rust last told: the window never adds or takes one away by itself.
export function useRunning(): readonly PluginRun[] {
  const [running, setRunning] = useState<readonly PluginRun[]>([]);
  useEffect(() => {
    let live = true;
    let told = false;
    const heard = onTold("pluginRuns", ({ payload }) => {
      told = true;
      if (live) setRunning(payload);
    });
    // Asked once it hears, for a window loaded while one runs; what was told meanwhile is newer than the answer.
    void heard
      .then(pluginRuns)
      .then((now) => {
        if (live && !told) setRunning(now);
      })
      .catch(() => undefined);
    return () => {
      live = false;
      void heard.then((off) => off()).catch(() => undefined);
    };
  }, []);
  return running;
}
