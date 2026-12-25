import { useEffect, useLayoutEffect, useRef } from "react";
import type { Mounted } from "../api/pluginSheets";
import { fill, t } from "../locales";
import { handsOver, queued, within } from "../saving";
import { sized } from "./blocks";
import { type Bridge, CALL_TIMEOUT_MS, type Method } from "./bridge";
import { mountPlugin } from "./frame";
import { handWhile, oneGesture } from "./gesture";
import { PING_METHOD } from "./health";
import { ownPlace } from "./homes";
import { grantsOf, useHosted } from "./host";
import { reads, WRITES } from "./methods";
import { copies, opens, wentBy } from "./opening";
import { holdOn } from "./sheetHold";
import { keepsFocus, outOfSight } from "./sheetLeaving";

export const SHEET_CHANGED = "sheet.changed";
export const SHEET_RESIZE = "sheet.resize";
export const SHEET_HOLD = "sheet.hold";
const SHEET_TIMEOUT_MS = 2_000;
// For what a page already gone had sent.
const ON_THEIR_WAY_MS = 150;

const sheetPermission = (plugin: string, kind: string): string =>
  kind.startsWith(`${plugin}/`) ? "ui.sheets" : "ui.sheets-others";

const lastTall = new Map<string, string>();

const sizedAsLast = (framed: () => HTMLIFrameElement, page: string): Method["run"] => {
  const size = sized(framed);
  return async (args) => {
    const done = await size(args);
    lastTall.set(page, framed().style.height);
    return done;
  };
};

// What a sheet asked to write and has not ended, so whoever opens the document next reads it all. Its tasks wait their
// own turn, which may be long, and hold no document.
const underWay = () => {
  const going = new Set<Promise<unknown>>();
  return {
    add: (work: Promise<unknown>) => {
      going.add(work);
      const over = () => going.delete(work);
      work.then(over, over);
    },
    ended: () => Promise.allSettled([...going]),
  };
};

const useOwner = (id: string) => useHosted().plugins.find((one) => one.id === id);

interface BorderProps {
  readonly plugin: string;
  readonly plain: boolean;
  readonly onTurn: (plain: boolean) => void;
}

export function SheetBorder({ plugin, plain, onTurn }: BorderProps) {
  const name = useOwner(plugin)?.name ?? plugin;
  return (
    <div
      data-sheet-border
      className="flex shrink-0 items-center justify-end gap-3 px-4 pb-1 text-[11.5px] text-faint"
    >
      {!plain && <span className="min-w-0 truncate">{fill("pluginSheetBy", name)}</span>}
      <button
        type="button"
        onClick={() => onTurn(!plain)}
        className="shrink-0 rounded-md px-2 py-1 text-accent hover:bg-hover"
      >
        {plain ? fill("pluginSheetWith", name) : t("pluginSheetPlain")}
      </button>
    </div>
  );
}

interface Props {
  readonly file: string;
  readonly mounted: Mounted;
  readonly body: string;
  /** The person asked to only read it. */
  readonly reading?: boolean;
  /** How many times the window saved the document by itself, as it does with what a crash left. */
  readonly saved?: number;
  readonly onFailed: (name: string) => void;
}

export default function PluginSheet({
  file,
  mounted,
  body,
  reading = false,
  saved = 0,
  onFailed,
}: Props) {
  const into = useRef<HTMLDivElement>(null);
  const owner = useOwner(mounted.plugin);
  const { kind, entry, layout } = mounted;
  const sheet = { ...mounted.sheet, writable: mounted.sheet.writable && !reading };
  // What was written before the person turned to reading still lands.
  const takes = useRef(mounted.sheet.writable);
  takes.current = mounted.sheet.writable;
  const page = layout === "own" ? sheet.doc : null;
  const told = useRef(sheet);
  told.current = sheet;
  const gone = useRef(onFailed);
  gone.current = onFailed;
  const bridge = useRef<Bridge | null>(null);
  const framed = useRef<HTMLIFrameElement | null>(null);
  const answers = useRef(false);
  const runs =
    owner &&
    JSON.stringify([
      owner.id,
      owner.print,
      owner.granted,
      owner.off,
      owner.hears,
      ownPlace(owner.id),
    ]);

  // Before the place it stands in goes: a frame taken out of the page drops the keys it had not got to.
  // biome-ignore lint/correctness/useExhaustiveDependencies: with the frame the effect below mounts
  useLayoutEffect(
    () => () => {
      if (framed.current) answers.current = outOfSight(framed.current);
    },
    [runs, kind, entry, layout, page],
  );

  // biome-ignore lint/correctness/useExhaustiveDependencies: another document is another page, though a ref tells it
  useEffect(() => {
    if (!owner || !into.current) return;
    let here = true;
    const gesture = oneGesture();
    const hand = handWhile(() => here, gesture);
    const methods: Record<string, Method> = { ...reads(owner.id) };
    const went = wentBy(methods);
    Object.assign(
      methods,
      opens(owner.id, () => here, hand, went),
      copies(owner.id, () => here, hand),
    );
    const permission = sheetPermission(owner.id, kind);
    const hold =
      page === null
        ? null
        : holdOn({ plugin: owner.id, doc: page, file, writable: () => takes.current }, methods);
    if (hold) methods[SHEET_HOLD] = { permission, run: hold.say };
    const going = underWay();
    const tall = `${owner.id}/${entry}`;
    if (layout === "days")
      methods[SHEET_RESIZE] = { permission, run: sizedAsLast(() => mount.frame, tall) };
    const mount = mountPlugin(
      into.current,
      { id: owner.id, page: "sheet", entry, hears: owner.hears, sheet: told.current },
      {
        methods,
        grants: grantsOf(owner),
        off: owner.off,
        acting: () => here && gesture.recent(),
        away: () => !here,
        hand,
        onActed: gesture.made,
        onLined: (work, method) => {
          if (!(method in WRITES)) going.add(work);
        },
        onStopped: (fault) => {
          if (here && fault) gone.current(owner.name);
        },
      },
    );
    const { frame } = mount;
    // Its name is for a screen reader: as a title it would float over the whole sheet.
    frame.removeAttribute("title");
    frame.setAttribute("aria-label", owner.name);
    frame.className = layout === "own" ? "h-full w-full border-0" : "block w-full border-0";
    if (layout === "days") frame.style.height = lastTall.get(tall) ?? "";
    bridge.current = mount.bridge;
    framed.current = frame;
    // Closing Tisty hears every key the page had waiting; a page too busy to answer keeps nobody in.
    const offered = handsOver({
      open: () => true,
      handed: () =>
        within(mount.bridge.call(PING_METHOD, {}, SHEET_TIMEOUT_MS), SHEET_TIMEOUT_MS).then(
          () => true,
          () => true,
        ),
    });
    return () => {
      here = false;
      offered();
      bridge.current = null;
      framed.current = null;
      const away = keepsFocus(frame, () => false);
      // Its answer comes after every key it had waiting and every word it had sent.
      const patience = answers.current ? SHEET_TIMEOUT_MS : ON_THEIR_WAY_MS;
      // Each wait ends by itself: the bridge's own stands still while a question of the plugin is open.
      const lastWords = within(mount.bridge.call(PING_METHOD, {}, patience), patience)
        .catch(() => undefined)
        .then(() => within(going.ended(), CALL_TIMEOUT_MS))
        .catch(() => undefined)
        .finally(() => {
          away();
          mount.stop();
        })
        // The page goes, what it asked to write does not: whoever opens the document next reads all of it.
        .then(going.ended);
      if (hold) hold.close(lastWords);
      else void queued(file, () => lastWords);
    };
  }, [runs, kind, entry, layout, page]);

  const first = useRef(true);
  const said = JSON.stringify(sheet);
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    const now = bridge.current;
    if (now && !now.stopped)
      void now.call(SHEET_CHANGED, told.current, SHEET_TIMEOUT_MS).catch(() => undefined);
  }, [said, body, saved]);

  if (!owner) return null;
  return <div ref={into} className={layout === "own" ? "min-h-0 flex-1" : "shrink-0"} />;
}
