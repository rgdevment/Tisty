import { useEffect, useMemo, useRef, useState } from "react";
import type { BlockAnswer, CommandDone } from "tisty-api";
import { type BlockShowing, copied } from "../api/app";
import { onToldHere } from "../api/events";
import type { Line } from "../api/linkedFiles";
import { pluginBlock, pluginBlockOrder } from "../api/plugins";
import { fill, t } from "../locales";
import ComparedLines from "../ui/ComparedLines";
import Modal from "../ui/Modal";
import { mild, strong } from "../ui/Rows";
import WindowChrome from "../ui/WindowChrome";
import { argued } from "./argued";
import BlockHeader, { type Pressed } from "./BlockHeader";
import { BridgeRefusal, type Method } from "./bridge";
import { mountPlugin, type PluginFrame } from "./frame";
import { commanded, handWhile, oneGesture } from "./gesture";
import { answered, hearsFalls, PING_METHOD, stopAll } from "./health";
import { COMMAND_METHOD, grantsOf, spokenAs } from "./host";
import { forgetItems, readItems } from "./items";
import { givesTheKeys } from "./keysKept";
import { checks, reads } from "./methods";
import { copies } from "./opening";
import { namedAfter, saves } from "./saving";
import { nameless, notDone, notWritten } from "./saying";
import { tellsDone } from "./tellsDone";
import { tended } from "./tended";
import { leftHeld, leftLanded } from "./unlanded";
import { writesEnded } from "./writing";

export const BLOCK_GET = "block.get";
export const BLOCK_UPDATE = "block.update";
export const BLOCK_PROPOSE = "block.propose";
export const BLOCK_HOLD = "block.hold";
export const BLOCK_DECIDED = "block.decided";
const WRITES = "blocks.write";
const BLOCKS = "ui.blocks";
const LONGEST = 200_000;
const MOST_PAIRS = 1_000_000;
const ARMED_AFTER_MS = 700;
// A menu stays open for as long as the person looks at it, and its command with it.
const MENU_OPEN_MS = 3_600_000;
const LAST_WORDS_MS = 2_000;

const asksBack = (answer: unknown): boolean => {
  const said: Partial<Record<keyof CommandDone, unknown>> =
    typeof answer === "object" && answer !== null ? answer : {};
  return said.back === true;
};

const said = (args: unknown): string => {
  const { source } = argued(args, ["source"]);
  if (typeof source !== "string" || source.length > LONGEST) throw new BridgeRefusal("invalid");
  return source;
};

// As Rust writes it back: no carriage returns, and a last line break is no line of its own.
const asWritten = (text: string): string[] =>
  text.replace(/\r/g, "").replace(/\n$/, "").split("\n");

// Lines in common kept in order, the rest as taken out and put in: enough for a block's few lines.
export const linesBetween = (was: string, now: string): Line[] => {
  const a = asWritten(was);
  const b = asWritten(now);
  // Past this a table of every pair costs too much: shown whole, taken out then put in.
  if (a.length * b.length > MOST_PAIRS)
    return [
      ...a.map((text) => ({ side: "tisty" as const, text })),
      ...b.map((text) => ({ side: "file" as const, text })),
    ];
  const kept = Array.from({ length: a.length + 1 }, () => new Array<number>(b.length + 1).fill(0));
  for (let i = a.length - 1; i >= 0; i--)
    for (let j = b.length - 1; j >= 0; j--)
      kept[i][j] =
        a[i] === b[j] ? kept[i + 1][j + 1] + 1 : Math.max(kept[i + 1][j], kept[i][j + 1]);
  const lines: Line[] = [];
  let i = 0;
  let j = 0;
  while (i < a.length && j < b.length) {
    if (a[i] === b[j]) {
      lines.push({ side: "same", text: a[i] });
      i++;
      j++;
    } else if (kept[i + 1][j] >= kept[i][j + 1]) lines.push({ side: "tisty", text: a[i++] });
    else lines.push({ side: "file", text: b[j++] });
  }
  for (; i < a.length; i++) lines.push({ side: "tisty", text: a[i] });
  for (; j < b.length; j++) lines.push({ side: "file", text: b[j] });
  return lines;
};

interface Props {
  readonly shown: BlockShowing;
  // Its plugin may run again after it stopped here: what the window shows is asked for anew.
  readonly onAgain?: () => void;
}

export default function BlockWindow({ shown, onAgain }: Props) {
  const plugin = useMemo(() => spokenAs(shown.plugin), [shown.plugin]);
  const block = plugin.contributes.blocks.find((one) => one.language === shown.language);
  const room = useRef<HTMLDivElement>(null);
  const source = useRef(shown.source);
  const known = useRef(shown.source);
  const mounted = useRef<PluginFrame | null>(null);
  const [proposed, setProposed] = useState<string | null>(null);
  // One change waits for the person at a time; another asked meanwhile is refused as busy.
  const pending = useRef<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [moved, setMoved] = useState(false);
  const [armedFor, setArmedFor] = useState(0);
  const [asking, setAsking] = useState(0);
  const [unsaved, setUnsaved] = useState<boolean | null>(null);
  const [saving, setSaving] = useState(false);
  const [told, setTold] = useState<string | null>(null);
  const runs = useRef<Pressed | null>(null);
  const [stopped, setStopped] = useState<
    "pluginBlockStopped" | "pluginBlockStoppedLost" | "pluginBlockStoppedKept" | null
  >(null);
  // The words the page still held when it stopped, which only Tisty has now.
  const left = useRef("");
  const [taken, setTaken] = useState(false);
  // Lets the window close without asking, once words with no other copy were copied.
  const freed = useRef(() => {});
  // One write at a time: each is judged against the text the one before it left.
  const writing = useRef(false);

  const landed = (now: string) => {
    source.current = now;
    setNote(null);
    if (left.current === "" || left.current !== now) return;
    leftLanded(shown.plugin.id, now);
    left.current = "";
    setStopped("pluginBlockStopped");
  };
  const landedNow = useRef(landed);
  landedNow.current = landed;

  const documentTitle = shown.paper.title;
  const blockTitle = block?.title;
  useEffect(() => {
    if (!room.current) return;
    source.current = shown.source;
    known.current = shown.source;
    // What was lost or left stays said, even once the plugin runs again.
    setStopped((was) => (was === "pluginBlockStopped" ? null : was));
    freed.current = () => {};
    let here = true;
    const gesture = oneGesture();
    let running = 0;
    const hand = handWhile(
      () => here,
      commanded(() => running > 0, gesture),
    );
    const written = (now: string) => {
      landedNow.current(now);
      known.current = now;
    };
    const methods: Record<string, Method> = {
      ...reads(plugin.id),
      ...checks(plugin),
      ...tellsDone(
        {
          ...copies(plugin.id, () => here, hand),
          ...saves(
            plugin.id,
            () => here,
            hand,
            async () => namedAfter(documentTitle, await pluginBlockOrder().catch(() => 0)),
          ),
        },
        setTold,
      ),
      [BLOCK_GET]: {
        permission: BLOCKS,
        run: async (args) => {
          argued(args, []);
          known.current = source.current;
          return { language: shown.language, source: source.current, asks: shown.asks };
        },
      },
      [BLOCK_UPDATE]: {
        permission: WRITES,
        lasting: true,
        run: async (args) => {
          const now = said(args);
          if (shown.asks) throw new BridgeRefusal("unfit", { data: { cause: "change" } });
          // The diff the person is reading must stay true to the block until they decide.
          if (pending.current !== null || writing.current) throw new BridgeRefusal("busy");
          writing.current = true;
          setSaving(true);
          try {
            const says = await pluginBlock({ kind: "write", now, over: known.current });
            if (says === null) written(now);
            else {
              source.current = says;
              throw new BridgeRefusal("changed");
            }
          } catch (e) {
            if (e instanceof BridgeRefusal) throw e;
            setNote(notWritten(e));
            throw new BridgeRefusal("failed", { reason: nameless(e) });
          } finally {
            writing.current = false;
            setSaving(false);
          }
          return null;
        },
      },
      // The answer is only that it was heard: the person decides later, and the plugin is told then.
      [BLOCK_PROPOSE]: {
        permission: BLOCKS,
        run: async (args) => {
          const now = said(args);
          if (pending.current !== null || writing.current) throw new BridgeRefusal("busy");
          pending.current = now;
          setProposed(now);
          setAsking((times) => times + 1);
          return null;
        },
      },
    };
    // What the document already says, or nothing, tells only that there was something the page could not hand over.
    const isHandedOver = (words: string) =>
      words !== "" && asWritten(words).join("\n") !== asWritten(source.current).join("\n");
    const endedWith = (words: string | null): boolean => {
      if (words === null) {
        setStopped((was) => was ?? "pluginBlockStopped");
        return true;
      }
      if (!isHandedOver(words)) {
        setStopped("pluginBlockStoppedLost");
        return true;
      }
      left.current = words;
      setTaken(false);
      setStopped("pluginBlockStoppedKept");
      return leftHeld(plugin, words);
    };
    let holds = false;
    let words: string | null = null;
    let told: Promise<unknown> = Promise.resolve();
    const holding = (said: string | null) => {
      const now = said !== null;
      words = said;
      setUnsaved(now);
      const next = told.then(async () => {
        if (holds === now) return;
        await pluginBlock({ kind: "unsaved", unsaved: now });
        holds = now;
      });
      told = next.catch(() => {});
      return next;
    };
    const letGo = () => void holding(null).catch(() => {});
    methods[BLOCK_HOLD] = {
      permission: BLOCKS,
      run: async (args) => {
        const nothing = argued(args, ["source"]).source === null;
        const now = nothing ? null : said(args);
        setTold(null);
        await holding(now);
        return null;
      },
    };
    void forgetItems(plugin.id);
    const frame = mountPlugin(
      room.current,
      { id: plugin.id, page: "block-window", entry: shown.window, from: plugin },
      {
        methods,
        grants: grantsOf(plugin),
        off: plugin.off,
        acting: () => here && (running > 0 || gesture.recent()),
        hand,
        onActed: gesture.made,
        onStopped: () => {
          // With no other copy of them, the window still asks before it closes over the words.
          if (!here || endedWith(words)) letGo();
          else freed.current = letGo;
          setUnsaved(null);
        },
      },
    );
    frame.frame.className = "h-full w-full border-0";
    if (blockTitle) frame.frame.setAttribute("aria-label", blockTitle);
    mounted.current = frame;
    runs.current = async ({ command, menu }, left) => {
      setTold(null);
      if (menu) {
        givesTheKeys(frame.frame);
        const closed = await frame.bridge.call(COMMAND_METHOD, { command, left }, MENU_OPEN_MS);
        return asksBack(closed);
      }
      running += 1;
      try {
        await tended(plugin.id, frame.bridge.call(COMMAND_METHOD, { command }));
      } finally {
        running -= 1;
      }
      return false;
    };
    // The answer comes behind whatever the page had already sent, so all it holds is known by then.
    const saidAll = async () => {
      const { bridge } = frame;
      if (bridge.heard && !bridge.stopped)
        await bridge.call(PING_METHOD, null, LAST_WORDS_MS).catch((error: unknown) => {
          if (!bridge.stopped && !answered(error)) throw error;
        });
      await told;
      await writesEnded(plugin.id);
    };
    // A page that stays silent is not told of: Tisty stops waiting by itself, and asks the person.
    const leaving = onToldHere("blockLeaving", ({ payload: round }) => {
      saidAll()
        .then(() => pluginBlock({ kind: "heard", round }))
        .catch(() => {});
    });
    leaving.then(() => (here ? pluginBlock({ kind: "answers" }) : null)).catch(() => {});
    return () => {
      here = false;
      void leaving.then((off) => off());
      mounted.current = null;
      frame.stop();
    };
  }, [shown.window, shown.language, shown.asks, shown.source, documentTitle, blockTitle, plugin]);

  useEffect(() => hearsFalls(), []);

  useEffect(() => {
    const heard = onToldHere("pluginItems", () => void readItems());
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  useEffect(() => {
    const heard = onToldHere("pluginsChanged", ({ payload }) => {
      if (payload.plugin !== shown.plugin.id) return;
      if (payload.stopped) stopAll(shown.plugin.id);
      else if (mounted.current?.bridge.stopped) onAgain?.();
    });
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, [shown.plugin.id, onAgain]);

  const press: Pressed = (item, left) =>
    (runs.current?.(item, left) ?? Promise.resolve(false)).catch((problem) => {
      if (mounted.current) setNote(notDone(plugin.name, problem));
      return false;
    });
  const standing = () => {
    if (saving || busy) return t("saving");
    if (unsaved === null) return null;
    return t(unsaved ? "pluginBlockUnsaved" : "pluginBlockSaved");
  };

  const waits = proposed !== null;
  useEffect(() => {
    if (!waits) return;
    const arming = setTimeout(() => setArmedFor(asking), ARMED_AFTER_MS);
    return () => clearTimeout(arming);
  }, [waits, asking]);

  const decided = (yes: boolean) => {
    const now = pending.current;
    // While the change the person took is being written, nothing else is decided on it.
    if (now === null || writing.current) return;
    const ended = (answer: BlockAnswer) => {
      pending.current = null;
      writing.current = false;
      setBusy(false);
      setProposed(null);
      setMoved(false);
      known.current = source.current;
      void mounted.current?.bridge
        .call(BLOCK_DECIDED, { answer, source: source.current })
        .catch(() => {});
    };
    if (!yes) return ended("declined");
    writing.current = true;
    setBusy(true);
    pluginBlock({ kind: "accept", now, over: source.current })
      .then((says) => {
        if (says === null) {
          landed(now);
          return ended("done");
        }
        source.current = says;
        writing.current = false;
        setBusy(false);
        setMoved(true);
        setAsking((times) => times + 1);
      })
      .catch((e) => {
        setNote(notWritten(e));
        ended("failed");
      });
  };

  const title = block?.title ?? plugin.name;
  return (
    <main className="relative flex h-full flex-col bg-desk font-sans">
      <WindowChrome flush />
      <BlockHeader
        plugin={plugin}
        paper={shown.paper}
        title={title}
        told={told}
        standing={standing()}
        onPress={press}
      />
      {note && (
        <p className="m-0 shrink-0 px-4 py-1.5 text-[12.5px] text-urgent" role="alert">
          {note}
        </p>
      )}
      {stopped && (
        <div className="flex shrink-0 items-center gap-3 px-4 py-1.5">
          <p className="m-0 text-[12.5px] text-urgent" role="alert">
            {fill(stopped, plugin.name)}
          </p>
          {stopped === "pluginBlockStoppedKept" && (
            <button
              type="button"
              className={mild}
              onClick={() =>
                void copied(left.current).then(
                  () => {
                    setTaken(true);
                    freed.current();
                  },
                  () => undefined,
                )
              }
            >
              {t(taken ? "asideCopied" : "copyIt")}
            </button>
          )}
        </div>
      )}
      <div ref={room} className="min-h-0 flex-1" />
      {proposed !== null && (
        <div className="tisty-own contents">
          <Modal
            title={fill("pluginBlockProposes", plugin.name)}
            wide
            onClose={() => decided(false)}
          >
            <p className="text-[12.5px] text-soft">
              {fill("pluginBlockProposesWhy", shown.paper.title)}
            </p>
            {moved && (
              <p className="text-[12.5px] text-urgent" role="alert">
                {t("pluginBlockMoved")}
              </p>
            )}
            <ComparedLines
              jumps
              lines={linesBetween(source.current, proposed)}
              gone={t("pluginBlockNow")}
              came={t("pluginBlockProposed")}
            />
            <div className="mt-4 flex justify-end gap-2">
              <button type="button" className={mild} disabled={busy} onClick={() => decided(false)}>
                {t("pluginBlockRefuse")}
              </button>
              <button
                type="button"
                className={strong}
                disabled={busy || armedFor !== asking}
                onClick={() => decided(true)}
              >
                {t("pluginBlockAccept")}
              </button>
            </div>
          </Modal>
        </div>
      )}
    </main>
  );
}
