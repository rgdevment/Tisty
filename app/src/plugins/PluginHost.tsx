import { useEffect, useRef } from "react";
import type { OpenAsked, OpenPlugin } from "tisty-api";
import { pluginsOpen } from "../api/plugins";
import PluginAsking from "../ui/PluginAsking";
import { BridgeRefusal } from "./bridge";
import { kindsOf } from "./events";
import { mountPlugin, type PluginFrame } from "./frame";
import { answered, failed, faultOf, worked } from "./health";
import { COMMAND_METHOD, grantsOf, offered, setOpen, setRunner, useHosted } from "./host";
import { asksTargets } from "./linkedAsking";
import { proposes } from "./linkedProposing";
import { reads } from "./methods";
import { type Found, opens, setOpener } from "./opening";
import PluginWrote from "./PluginWrote";
import { mayShare, setProviders } from "./providing";
import { useThemeChosen, wearTheme } from "./theming";

interface Props {
  readonly load?: () => Promise<readonly OpenPlugin[]>;
  readonly onOpen?: (asked: OpenAsked) => Found | undefined;
}

// A plugin's main page runs out of sight when it answers commands, or when it hears events and has no view
// to hear them in: one with views hears through the views the person has open. One that shares runs to be asked.
export function inTheBack(plugin: OpenPlugin): boolean {
  const { commands, views } = offered(plugin);
  if (commands.length > 0 || mayShare(plugin)) return true;
  return kindsOf(plugin.hears).size > 0 && views.length === 0;
}

interface Kept {
  readonly frame: PluginFrame;
  // What its frame was made with: the same, and the frame stays.
  readonly made: string;
}

// The main page of each plugin with commands runs here, out of sight, and answers them.
export default function PluginHost({ load = pluginsOpen, onOpen }: Props) {
  const keep = useRef<HTMLDivElement>(null);
  const opened = useRef(onOpen);
  opened.current = onOpen;

  useEffect(() => {
    setOpener((asked) => opened.current?.(asked));
    return () => setOpener(null);
  }, []);

  const { plugins } = useHosted();
  const wanted = useThemeChosen();
  useEffect(() => {
    wearTheme(plugins);
    return () => wearTheme([]);
  }, [plugins, wanted]);

  const frames = useRef(new Map<string, Kept>());
  const running = useRef(new Map<string, number>());

  useEffect(() => {
    const kept = frames.current;
    const count = (plugin: string, by: number) =>
      running.current.set(plugin, (running.current.get(plugin) ?? 0) + by);
    setRunner((plugin, asked) => {
      const frame = kept.get(plugin)?.frame;
      if (!frame) return Promise.reject(new BridgeRefusal("stopped"));
      count(plugin, 1);
      // A command answered in time shows the plugin works; silence or garbage counts against it.
      return frame.bridge
        .call(COMMAND_METHOD, asked)
        .then(
          (value) => {
            worked(plugin);
            return value;
          },
          (error: unknown) => {
            const fault = faultOf(error);
            if (fault) void failed(plugin, fault);
            else if (answered(error)) worked(plugin);
            throw error;
          },
        )
        .finally(() => count(plugin, -1));
    });
    setProviders((id) => {
      const frame = kept.get(id)?.frame;
      return frame && !frame.bridge.stopped ? { id, bridge: frame.bridge } : undefined;
    });
    return () => {
      setRunner(null);
      setProviders(null);
      for (const { frame } of kept.values()) frame.stop();
      kept.clear();
    };
  }, []);

  useEffect(() => {
    let live = true;
    void load()
      .catch(() => [])
      .then((open) => live && setOpen(open));
    return () => {
      live = false;
      setOpen(null);
    };
  }, [load]);

  // The frames follow the open list: one that left it stops, one that came back, was granted anew or was
  // updated starts, and one that only changed its words stays as it is.
  useEffect(() => {
    const wantedNow = new Map(plugins.filter(inTheBack).map((one) => [one.id, one]));
    for (const [id, { frame }] of [...frames.current]) {
      if (wantedNow.has(id)) continue;
      frame.stop();
      frames.current.delete(id);
    }
    for (const plugin of wantedNow.values()) {
      const made = JSON.stringify([plugin.print, plugin.granted, plugin.hears ?? []]);
      const before = frames.current.get(plugin.id);
      if (before?.made === made && !before.frame.bridge.stopped) continue;
      before?.frame.stop();
      if (!keep.current) return;
      const commanded = () => (running.current.get(plugin.id) ?? 0) > 0;
      const frame = mountPlugin(
        keep.current,
        { id: plugin.id, hears: plugin.hears },
        {
          // Out of sight, a plugin moves the window or asks the person only while one of its commands runs.
          methods: {
            ...reads(plugin.id),
            ...opens(plugin.id, commanded),
            ...asksTargets(plugin, commanded),
            ...proposes(plugin, commanded),
          },
          grants: grantsOf(plugin),
        },
      );
      frames.current.set(plugin.id, { frame, made });
    }
  }, [plugins]);

  return (
    <>
      <div ref={keep} hidden aria-hidden="true" />
      <PluginWrote onOpen={(asked) => opened.current?.(asked)} />
      <PluginAsking />
    </>
  );
}
