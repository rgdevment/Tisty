import { useCallback, useEffect, useRef, useState } from "react";
import type { LinkGroup } from "tisty-api";
import { onFocused, onTold, tellWindows } from "../api/events";
import type { OpenPlugin } from "../api/pluginOpened";
import { pluginLoaded, pluginLoading, pluginsOpened } from "../api/pluginStart";
import { pluginCaptured, pluginsOpen } from "../api/plugins";
import PluginAsking from "../ui/PluginAsking";
import { PluginSheetAsk } from "../ui/PluginSheets";
import { importsAgents } from "./agentsImporting";
import { writesAgents, writesHooks } from "./agentsProposing";
import { BridgeRefusal, CALL_TIMEOUT_MS } from "./bridge";
import {
  CAPTURE_METHOD,
  type CaptureEnded,
  type CaptureHanded,
  endedAs,
  notKept,
} from "./captures";
import { openedWith } from "./carrying";
import { mountPlugin, type PluginFrame } from "./frame";
import { type Gesture, handOf, oneGesture } from "./gesture";
import { hearsFalls, reopened, stopAll } from "./health";
import { ownPlace } from "./homes";
import { COMMAND_METHOD, grantsOf, openPlugins, setOpen, setRunner, useHosted } from "./host";
import { forgetItems, readItems } from "./items";
import { answersKeys } from "./keyed";
import { lookAgain } from "./lacking";
import { asksTargets, takenBack } from "./linkedAsking";
import { proposes } from "./linkedProposing";
import { setGroups } from "./linksSeen";
import { reads } from "./methods";
import { notices, onPressed, openPressed } from "./noticing";
import {
  inTheBack,
  madeOf,
  OPENING_MS,
  opensFirst,
  sleeps,
  takesCaptures,
  usedAtOf,
  useOnDemand,
} from "./onDemand";
import { type Found, opens, setOpener, type Thing, withinReach } from "./opening";
import PluginRunning from "./PluginRunning";
import PluginShut from "./PluginShut";
import PluginWrote from "./PluginWrote";
import { runs } from "./processAsking";
import { setProviders } from "./providing";
import { rounds } from "./rounds";
import { seeWays } from "./sheets";
import { started } from "./starting";
import { tended } from "./tended";
import { useThemeChosen, wearTheme } from "./theming";
import { readTrees } from "./trees";
import { useSleepers } from "./useSleepers";
import { wentSeen } from "./went";
import { backAgain } from "./whereabouts";
import { told, toldDoc } from "./wrote";

interface Props {
  readonly load?: () => Promise<readonly OpenPlugin[]>;
  readonly onOpen?: (asked: Thing) => Found | undefined;
  readonly onView?: (plugin: string, view: string) => void;
  readonly groups?: () => readonly LinkGroup[];
}

// A start that could not be written down goes on all the same: what is lost is a hint for the next one.
const noted = (work: Promise<void>): Promise<void> => work.catch(() => undefined);

interface Kept {
  readonly frame: PluginFrame;
  // What its frame was made with, and where it loaded: the same, and the frame stays.
  readonly made: string;
  readonly place: string | undefined;
  readonly gesture: Gesture;
}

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
  const {
    wanted: summoned,
    hold,
    stays,
  } = useOnDemand((id) => usedAtOf(id, frames.current.get(id)?.frame.bridge));
  const placing = useRef(new Map<string, (() => void)[]>());
  const asleep = useRef(new Map<string, string>());
  // While Tisty opens, the plugins whose turn came; null once it opened, when any may run.
  const [turns, setTurns] = useState<ReadonlySet<string> | null>(() => new Set());

  // Not with a timer: hidden in the tray, this window's run a minute apart.
  const placed = useCallback(async (plugin: string): Promise<Kept | undefined> => {
    if (!frames.current.has(plugin))
      await new Promise<void>((done) => {
        placing.current.set(plugin, [...(placing.current.get(plugin) ?? []), done]);
      });
    return frames.current.get(plugin);
  }, []);

  const page = useCallback((plugin: string) => frames.current.get(plugin)?.frame.bridge, []);
  const opening = useCallback(async (id: string) => (await placed(id))?.frame.bridge, [placed]);
  useSleepers(plugins, turns === null, { hold, opened: opening, now: page });

  useEffect(() => {
    const kept = frames.current;
    const count = (plugin: string, by: number) =>
      running.current.set(plugin, (running.current.get(plugin) ?? 0) + by);
    setRunner(async (plugin, asked) => {
      const waits = openPlugins().some((one) => one.id === plugin && sleeps(one));
      const release = waits ? hold(plugin) : undefined;
      count(plugin, 1);
      try {
        const one = waits ? await placed(plugin) : kept.get(plugin);
        if (!one) throw new BridgeRefusal("stopped");
        const { bridge } = one.frame;
        one.gesture.made();
        const told = await withinReach(plugin, asked);
        const call =
          waits && !bridge.heard
            ? bridge.call(COMMAND_METHOD, told, OPENING_MS)
            : bridge.call(COMMAND_METHOD, told);
        return await tended(plugin, call);
      } finally {
        count(plugin, -1);
        release?.();
      }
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
  }, [hold, placed]);

  // What the person kept in a plugin's mode goes to that plugin alone, and how it ended back to the capture that waits.
  // It is no command: it moves the window, asks or syncs nothing.
  useEffect(() => {
    const handed = async ({ plugin, mode, text }: CaptureHanded): Promise<CaptureEnded> => {
      if (!openPlugins().some((one) => one.id === plugin)) return { how: "off" };
      const release = hold(plugin);
      try {
        const frame = (await placed(plugin))?.frame;
        if (!frame || frame.bridge.stopped) return { how: "off" };
        const within = frame.bridge.heard ? CALL_TIMEOUT_MS : OPENING_MS;
        const asked = frame.bridge.call(CAPTURE_METHOD, { capture: mode, text }, within);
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
  }, [hold, placed]);

  useEffect(() => {
    const heard = onTold("pluginWanted", ({ payload }) => {
      void backAgain(payload)
        .catch(() => undefined)
        .then(() => tellWindows("pluginTried", payload))
        .catch(() => undefined);
    });
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  useEffect(() => {
    const heard = onTold("pluginDoc", ({ payload }) => toldDoc(payload.plugin, payload.doc));
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  useEffect(() => {
    const heard = onTold("pluginTask", ({ payload }) => told(payload.plugin, payload.task));
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  useEffect(() => {
    const heard = onTold("pluginsChanged", ({ payload: { plugin, taken, stopped } }) => {
      if (plugin && taken) takenBack(plugin, taken);
      if (plugin && stopped) stopAll(plugin);
      void reopened().catch(() => undefined);
    });
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  useEffect(() => hearsFalls(), []);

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
    let live = true;
    // One at a time, each named on disk before it runs: if Tisty goes down, the next start knows with which.
    const inTurn = async (open: readonly OpenPlugin[]) => {
      if (!live) return;
      setOpen(open);
      for (const one of open.filter(
        (each) => inTheBack(each) && (!sleeps(each) || opensFirst(each)),
      )) {
        const { id } = one;
        await noted(pluginLoading(id));
        if (!live) return;
        if (sleeps(one)) hold(id)();
        setTurns((was) => new Set(was).add(id));
        await started(() => frames.current.get(id)?.frame);
        if (!live) return;
        await noted(pluginLoaded());
      }
    };
    setTurns(new Set());
    void openedWith(load)
      .catch((): readonly OpenPlugin[] => [])
      .then(async (open) => {
        // So once the list is in it is known whether what is missing from it was turned off by the person.
        await wentSeen();
        return inTurn(open);
      })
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
  }, [load, hold]);

  // The frames follow the open list: one that left it stops, one that came back, was granted anew or was
  // updated starts, and one that only changed its words stays as it is.
  useEffect(() => {
    const onDemand = (one: OpenPlugin) => sleeps(one) || takesCaptures(one);
    const here = (one: OpenPlugin) =>
      (inTheBack(one) && !sleeps(one)) ||
      ((summoned.has(one.id) || stays(one.id)) && onDemand(one));
    const wantedNow = new Map(plugins.filter(here).map((one) => [one.id, one]));
    // Stopped while it slept, it starts anew.
    for (const id of [...asleep.current.keys()])
      if (!plugins.some((one) => one.id === id)) asleep.current.delete(id);
    for (const [id, { frame, made }] of [...frames.current]) {
      if (wantedNow.has(id)) continue;
      if (plugins.some((one) => one.id === id && sleeps(one))) asleep.current.set(id, made);
      frame.stop();
      frames.current.delete(id);
    }
    for (const plugin of wantedNow.values()) {
      if (turns && !turns.has(plugin.id)) continue;
      const made = madeOf(plugin);
      const place = ownPlace(plugin.id);
      const before = frames.current.get(plugin.id);
      const same = before?.made === made && before.place === place;
      if (same && !before.frame.bridge.stopped) continue;
      before?.frame.stop();
      if (!keep.current) return;
      const commanded = () => (running.current.get(plugin.id) ?? 0) > 0;
      // One that only slept finds its entries as it left them.
      if (asleep.current.get(plugin.id) !== made) void forgetItems(plugin.id);
      asleep.current.delete(plugin.id);
      const hand = handOf(commanded);
      const gesture = oneGesture(Number.POSITIVE_INFINITY);
      const frame = mountPlugin(
        keep.current,
        { id: plugin.id, page: "main", hears: sleeps(plugin) ? undefined : plugin.hears },
        {
          // Out of sight, a plugin moves the window, asks the person or sets out a round only while one of its commands runs.
          methods: {
            ...reads(plugin.id),
            ...opens(plugin.id, commanded, gesture),
            ...asksTargets(plugin, hand),
            ...proposes(plugin, hand),
            ...writesAgents(plugin, hand),
            ...writesHooks(plugin, hand),
            ...importsAgents(plugin, hand),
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
      frames.current.set(plugin.id, { frame, made, place, gesture });
    }
    for (const [id, waiting] of [...placing.current]) {
      const gone = !plugins.some((one) => one.id === id && onDemand(one));
      if (!gone && !frames.current.has(id)) continue;
      placing.current.delete(id);
      for (const done of waiting) done();
    }
  }, [plugins, turns, summoned, stays]);

  return (
    <>
      <div ref={keep} hidden aria-hidden="true" />
      <PluginWrote onOpen={(asked) => opened.current?.(asked)} />
      <PluginShut />
      <PluginSheetAsk />
      <PluginRunning />
      <PluginAsking />
    </>
  );
}
