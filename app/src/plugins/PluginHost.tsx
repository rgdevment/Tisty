import { useEffect, useRef, useState } from "react";
import type { LinkGroup, OpenAsked, OpenPlugin } from "tisty-api";
import { onFocused, onTold } from "../api/events";
import { pluginLoaded, pluginLoading, pluginsOpened } from "../api/pluginStart";
import { pluginCaptured, pluginsOpen } from "../api/plugins";
import PluginAsking from "../ui/PluginAsking";
import { PluginSheetAsk } from "../ui/PluginSheets";
import { writesAgents } from "./agentsProposing";
import { BridgeRefusal, CALL_TIMEOUT_MS } from "./bridge";
import {
  CAPTURE_METHOD,
  type CaptureEnded,
  type CaptureHanded,
  endedAs,
  notKept,
} from "./captures";
import { kindsOf } from "./events";
import { mountPlugin, type PluginFrame } from "./frame";
import { type Gesture, handOf, oneGesture } from "./gesture";
import { answered, failed, faultOf, reopened, worked } from "./health";
import {
  COMMAND_METHOD,
  grantsOf,
  offered,
  openPlugins,
  setOpen,
  setRunner,
  useHosted,
} from "./host";
import { forgetItems, readItems } from "./items";
import { answersKeys } from "./keyed";
import { lookAgain } from "./lacking";
import { asksTargets, takenBack } from "./linkedAsking";
import { proposes } from "./linkedProposing";
import { setGroups } from "./linksSeen";
import { reads } from "./methods";
import { notices, onPressed, openPressed } from "./noticing";
import { OPENING_MS, takesCaptures, useOnDemand } from "./onDemand";
import { type Found, opens, setOpener, withinReach } from "./opening";
import PluginRunning from "./PluginRunning";
import PluginWrote from "./PluginWrote";
import { runs } from "./processAsking";
import { mayShare, setProviders } from "./providing";
import { rounds } from "./rounds";
import { seeWays } from "./sheets";
import { started } from "./starting";
import { useThemeChosen, wearTheme } from "./theming";
import { readTrees } from "./trees";
import { told, toldDoc } from "./wrote";

interface Props {
  readonly load?: () => Promise<readonly OpenPlugin[]>;
  readonly onOpen?: (asked: OpenAsked) => Found | undefined;
  readonly onView?: (plugin: string, view: string) => void;
  readonly groups?: () => readonly LinkGroup[];
}

// One with views hears through those the person has open, and what is captured opens its page on demand.
export function inTheBack(plugin: OpenPlugin): boolean {
  const { commands, views, trees = [] } = offered(plugin);
  if (commands.length > 0 || trees.length > 0 || mayShare(plugin)) return true;
  return kindsOf(plugin.hears).size > 0 && views.length === 0;
}

// A start that could not be written down goes on all the same: what is lost is a hint for the next one.
const noted = (work: Promise<void>): Promise<void> => work.catch(() => undefined);

interface Kept {
  readonly frame: PluginFrame;
  // What its frame was made with: the same, and the frame stays.
  readonly made: string;
  readonly gesture: Gesture;
}

// A call answered in time shows the plugin works; silence or garbage counts against it.
const tended = (plugin: string, asked: Promise<unknown>): Promise<unknown> =>
  asked.then(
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
  );

// Cut off without an answer: the plugin may have done what it was asked, so nobody says it did not.
const unanswered = (error: unknown): boolean =>
  error instanceof BridgeRefusal && (error.code === "timeout" || error.code === "stopped");

// The main page of each plugin with commands runs here, out of sight, and answers them.
export default function PluginHost({ load = pluginsOpen, onOpen, onView, groups }: Props) {
  const keep = useRef<HTMLDivElement>(null);
  const opened = useRef(onOpen);
  opened.current = onOpen;
  const viewed = useRef(onView);
  viewed.current = onView;
  const grouped = useRef(groups);
  grouped.current = groups;

  useEffect(() => {
    answersKeys(true);
    setOpener((asked) => opened.current?.(asked));
    setGroups(() => grouped.current?.() ?? []);
    return () => {
      answersKeys(false);
      setOpener(null);
      setGroups(null);
    };
  }, []);

  useEffect(() => {
    const heard = onFocused(() => void lookAgain());
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  useEffect(
    () =>
      onPressed((plugin, open) => {
        void openPressed(plugin, open, (id, view) => viewed.current?.(id, view));
      }),
    [],
  );

  const { plugins } = useHosted();
  useEffect(() => {
    void seeWays(plugins).catch(() => undefined);
  }, [plugins]);
  const wanted = useThemeChosen();
  useEffect(() => {
    wearTheme(plugins);
    return () => wearTheme([]);
  }, [plugins, wanted]);

  const frames = useRef(new Map<string, Kept>());
  const running = useRef(new Map<string, number>());
  const [summoned, hold] = useOnDemand();
  const placing = useRef(new Map<string, (() => void)[]>());
  // While Tisty opens, the plugins whose turn came; null once it opened, when any may run.
  const [turns, setTurns] = useState<ReadonlySet<string> | null>(() => new Set());

  useEffect(() => {
    const kept = frames.current;
    const count = (plugin: string, by: number) =>
      running.current.set(plugin, (running.current.get(plugin) ?? 0) + by);
    setRunner((plugin, asked) => {
      const one = kept.get(plugin);
      if (!one) return Promise.reject(new BridgeRefusal("stopped"));
      const { frame, gesture } = one;
      count(plugin, 1);
      gesture.made();
      return withinReach(plugin, asked)
        .then((told) => tended(plugin, frame.bridge.call(COMMAND_METHOD, told)))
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

  // What the person kept in a plugin's mode goes to that plugin alone, and how it ended back to the capture that waits.
  // It is no command: it moves the window, asks or syncs nothing.
  useEffect(() => {
    const handed = async ({ plugin, mode, text }: CaptureHanded): Promise<CaptureEnded> => {
      if (!openPlugins().some((one) => one.id === plugin)) return { how: "off" };
      const running = () => frames.current.get(plugin)?.frame;
      const release = hold(plugin);
      try {
        // Not with a timer: hidden in the tray, this window's run a minute apart.
        if (!running())
          await new Promise<void>((done) => {
            placing.current.set(plugin, [...(placing.current.get(plugin) ?? []), done]);
          });
        const frame = running();
        if (!frame || frame.bridge.stopped) return { how: "off" };
        const within = frame.bridge.heard ? CALL_TIMEOUT_MS : OPENING_MS;
        const asked = frame.bridge.call(CAPTURE_METHOD, { mode, text }, within);
        return endedAs(await tended(plugin, asked));
      } finally {
        release();
      }
    };
    const heard = onTold("pluginCapture", ({ payload }) => {
      void handed(payload)
        .catch((error: unknown) =>
          unanswered(error) ? ({ how: "slow" } as const) : notKept(error),
        )
        .then((ended) => pluginCaptured(payload.ticket, ended))
        .catch(() => undefined);
    });
    const coming = onTold("capturing", ({ payload }) => hold(payload)());
    return () => {
      for (const one of [heard, coming]) void one.then((off) => off()).catch(() => undefined);
    };
  }, [hold]);

  useEffect(() => {
    const heard = onTold("pluginDoc", ({ payload }) => toldDoc(payload.plugin, payload.doc));
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  useEffect(() => {
    const heard = onTold("pluginTask", ({ payload }) => told(payload.plugin, payload.task));
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  useEffect(() => {
    const heard = onTold("pluginItems", () => void readItems());
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  // A plugin that left the list takes with it what it changed of its own entries, and its rows in the sidebar.
  useEffect(() => {
    void readItems();
    void readTrees();
  }, [plugins]);

  useEffect(() => {
    const heard = onTold("pluginTrees", () => void readTrees());
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  useEffect(() => {
    const heard = onTold("pluginsChanged", ({ payload: { plugin, taken } }) => {
      if (plugin && taken) takenBack(plugin, taken);
      void reopened().catch(() => undefined);
    });
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  useEffect(() => {
    let live = true;
    // One at a time, each named on disk before it runs: if Tisty goes down, the next start knows with which.
    const inTurn = async (open: readonly OpenPlugin[]) => {
      if (!live) return;
      setOpen(open);
      for (const { id } of open.filter(inTheBack)) {
        await noted(pluginLoading(id));
        if (!live) return;
        setTurns((was) => new Set(was).add(id));
        await started(() => frames.current.get(id)?.frame);
        if (!live) return;
        await noted(pluginLoaded());
      }
    };
    setTurns(new Set());
    void load()
      .catch((): readonly OpenPlugin[] => [])
      .then(inTurn)
      .finally(() => {
        if (!live) return;
        setTurns(null);
        void noted(pluginsOpened());
      });
    return () => {
      live = false;
      setOpen(null);
      // A window taken away before it opened is not a start that failed.
      void noted(pluginsOpened());
    };
  }, [load]);

  // The frames follow the open list: one that left it stops, one that came back, was granted anew or was
  // updated starts, and one that only changed its words stays as it is.
  useEffect(() => {
    const takes = (one: OpenPlugin) => summoned.has(one.id) && takesCaptures(one);
    const wantedNow = new Map(
      plugins.filter((one) => inTheBack(one) || takes(one)).map((one) => [one.id, one]),
    );
    for (const [id, { frame }] of [...frames.current]) {
      if (wantedNow.has(id)) continue;
      frame.stop();
      frames.current.delete(id);
    }
    for (const plugin of wantedNow.values()) {
      if (turns && !turns.has(plugin.id)) continue;
      const made = JSON.stringify([
        plugin.print,
        plugin.granted,
        plugin.off ?? [],
        plugin.hears ?? [],
      ]);
      const before = frames.current.get(plugin.id);
      if (before?.made === made && !before.frame.bridge.stopped) continue;
      before?.frame.stop();
      if (!keep.current) return;
      const commanded = () => (running.current.get(plugin.id) ?? 0) > 0;
      void forgetItems(plugin.id);
      const hand = handOf(commanded);
      const gesture = oneGesture(Number.POSITIVE_INFINITY);
      const frame = mountPlugin(
        keep.current,
        { id: plugin.id, page: "main", hears: plugin.hears },
        {
          // Out of sight, a plugin moves the window, asks the person or sets out a round only while one of its commands runs.
          methods: {
            ...reads(plugin.id),
            ...opens(plugin.id, commanded, gesture),
            ...asksTargets(plugin, hand),
            ...proposes(plugin, hand),
            ...writesAgents(plugin, hand),
            ...runs(plugin, hand),
            ...rounds(plugin.id, commanded),
            ...notices(plugin.id),
          },
          grants: grantsOf(plugin),
          off: plugin.off,
          acting: commanded,
          hand,
        },
      );
      frames.current.set(plugin.id, { frame, made, gesture });
    }
    for (const [id, waiting] of [...placing.current]) {
      const gone = !plugins.some((one) => one.id === id && takesCaptures(one));
      if (!gone && !frames.current.has(id)) continue;
      placing.current.delete(id);
      for (const done of waiting) done();
    }
  }, [plugins, turns, summoned]);

  return (
    <>
      <div ref={keep} hidden aria-hidden="true" />
      <PluginWrote onOpen={(asked) => opened.current?.(asked)} />
      <PluginSheetAsk />
      <PluginRunning />
      <PluginAsking />
    </>
  );
}
