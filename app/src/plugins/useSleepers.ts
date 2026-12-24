import { useEffect, useRef } from "react";
import type { OpenPlugin } from "../api/pluginOpened";
import { tongueNow } from "../locales";
import { type Bridge, BridgeRefusal } from "./bridge";
import { hearsFor } from "./hearing";
import { openPlugins } from "./host";
import { onChange } from "./lacking";
import { madeOf, OPENING_MS, opensFirst, setWaker, sleeps } from "./onDemand";
import { onSettings, SETTINGS_PERMISSION } from "./settingsTold";

interface Pages {
  // Keeps the page of a plugin open, or opens it, until it is let go.
  readonly hold: (plugin: string) => () => void;
  // Its page once it is open, and nothing if the plugin left meanwhile.
  readonly opened: (plugin: string) => Promise<Bridge | undefined>;
  readonly now: (plugin: string) => Bridge | undefined;
}

/** Opens the page of a plugin that sleeps for what happens in Tisty; `started` once the plugins that open with it did. */
export function useSleepers(plugins: readonly OpenPlugin[], started: boolean, pages: Pages) {
  const { hold, opened, now } = pages;
  const hearing = useRef(new Map<string, { readonly hears: string; readonly stop: () => void }>());
  const lastSaid = useRef(new Map<string, string>());

  useEffect(() => {
    setWaker((id) => {
      if (openPlugins().some((one) => one.id === id && sleeps(one))) hold(id)();
    });
    return () => setWaker(null);
  }, [hold]);

  // Only what changed joins or leaves: what came while they all did would be told to nobody.
  useEffect(() => {
    const asking = async (id: string, method: string, args: unknown, within?: number) => {
      const release = hold(id);
      try {
        const bridge = await opened(id);
        if (!bridge) throw new BridgeRefusal("stopped");
        return await bridge.call(method, args, bridge.heard ? within : OPENING_MS);
      } finally {
        release();
      }
    };
    const all = hearing.current;
    const sleepers = new Map(plugins.filter(sleeps).map((one) => [one.id, one]));
    for (const [id, { stop }] of [...all]) {
      if (sleepers.has(id)) continue;
      stop();
      all.delete(id);
    }
    for (const [id, one] of sleepers) {
      const first = opensFirst(one);
      const settles = first && one.granted.includes(SETTINGS_PERMISSION);
      const hears = JSON.stringify([one.hears, first, settles]);
      const before = all.get(id);
      if (before?.hears === hears) continue;
      const again = () => hold(id)();
      const stops = [
        hearsFor(
          one,
          (method, args, within) => asking(id, method, args, within),
          () => now(id),
        ),
        ...(first ? [onChange(id, again)] : []),
        ...(settles ? [onSettings(id, again)] : []),
      ];
      const stop = () => {
        for (const each of stops) each();
      };
      before?.stop();
      all.set(id, { hears, stop });
    }
  }, [plugins, hold, opened, now]);

  useEffect(() => {
    const all = hearing.current;
    return () => {
      for (const { stop } of all.values()) stop();
      all.clear();
    };
  }, []);

  // What it says outside its page is in one language and within what it was let do: with others, it says it again.
  useEffect(() => {
    if (!started) return;
    const first = plugins.filter(opensFirst);
    const before = lastSaid.current;
    lastSaid.current = new Map(first.map((one) => [one.id, `${madeOf(one)} ${tongueNow()}`]));
    for (const [id, said] of lastSaid.current) if (before.get(id) !== said) hold(id)();
  }, [plugins, started, hold]);
}
