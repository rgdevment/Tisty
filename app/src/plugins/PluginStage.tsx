import { useEffect, useRef, useState } from "react";
import type { PluginAhead } from "tisty-api";
import { fill, t } from "../locales";
import { importsAgents } from "./agentsImporting";
import { writesAgents, writesHooks } from "./agentsProposing";
import { allAhead, allowedOf } from "./ahead";
import { useBeside } from "./besideOf";
import { mountPlugin } from "./frame";
import { handWhile, oneGesture } from "./gesture";
import { grantsOf, official, useHosted, viewNames, viewOf } from "./host";
import { escapesIn } from "./keyed";
import { givesTheKeys } from "./keysKept";
import { asksTargets } from "./linkedAsking";
import { proposes } from "./linkedProposing";
import { reads } from "./methods";
import { notices } from "./noticing";
import { copies, leaves, opens } from "./opening";
import { runs } from "./processAsking";
import { rounds } from "./rounds";
import { saves } from "./saving";
import { settling } from "./settling";
import { tellsShut } from "./shut";
import ViewLoading, { ViewCover } from "./ViewLoading";

// Past it, a view that never asked for what it said it would is seen as it is, with whatever it says.
export const OPENS_WITHIN_MS = 10_000;

// Focused any sooner, WebView2 leaves the window believing it has no focus, and the frame's shortcuts are dropped.
const focusOnceLoaded = (frame: HTMLIFrameElement) => {
  const page = frame.ownerDocument;
  const from = page.activeElement;
  const loaded = () => {
    const now = page.activeElement;
    if (now === from || now === page.body) givesTheKeys(frame);
  };
  frame.addEventListener("load", loaded, { once: true });
};

const NEAR = "links.getNetwork";

const inAField = (target: EventTarget | null): boolean =>
  target instanceof Element &&
  target.closest("input, textarea, select, [contenteditable]") !== null;

// On a ground of its own, so the page under it can neither cover it nor lose it in its colours.
const WhoseView = ({ name }: { readonly name: string }) => (
  <span
    data-view-by
    className="pointer-events-none min-w-0 truncate rounded-md bg-bg px-1.5 py-px text-[11.5px] text-faint"
  >
    {fill("pluginSheetBy", name)}
  </span>
);

interface Props {
  readonly plugin?: string;
  readonly view?: string;
  readonly near?: string;
  // Whether the person was already seeing a wait before the view was known.
  readonly waited?: boolean;
  readonly onGone: () => void;
  readonly onLeave?: () => void;
  // Whether Escape leaves it from anywhere in the window, and not only from inside its page.
  readonly escapes?: boolean;
}

export default function PluginStage({
  plugin,
  view,
  near: asked,
  waited = false,
  onGone,
  onLeave,
  escapes = false,
}: Props) {
  const into = useRef<HTMLDivElement>(null);
  const [covered, setCovered] = useState(true);
  const [busy, setBusy] = useState(true);
  const [stopped, setStopped] = useState(false);
  const [times, setTimes] = useState(0);
  const answers = useRef(false);
  answers.current = !busy && !covered && !stopped;
  const { plugins, loaded } = useHosted();
  const shown = viewOf(plugins, plugin, view);
  const gone = useRef(onGone);
  gone.current = onGone;
  const leaving = useRef(onLeave);
  leaving.current = onLeave;

  // Also when they come back to it from Settings, which stood in its place while they shut it there.
  useEffect(() => {
    if (!loaded || shown) return;
    if (plugin) void tellsShut(plugin);
    gone.current();
  }, [loaded, shown, plugin]);

  const seen = shown !== undefined;
  useEffect(() => {
    if (!escapes || !seen) return;
    // Heard after the rest of the window, so a menu or a dialog open over the view shuts first.
    const leave = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented || inAField(e.target)) return;
      e.preventDefault();
      const frame = answers.current ? into.current?.querySelector("iframe") : null;
      if (!frame || !escapesIn(frame)) leaving.current?.();
    };
    window.addEventListener("keydown", leave);
    return () => window.removeEventListener("keydown", leave);
  }, [escapes, seen]);

  const owner = shown?.plugin;
  const { known, near } = useBeside(owner?.id, asked);
  const entry = shown?.item.entry;
  const ownHeader = shown?.item.header === "own";
  const opening = shown?.item.opening ?? "tisty";
  const asks = useRef<readonly PluginAhead[]>([]);
  asks.current = shown?.item.ahead ?? [];
  // biome-ignore lint/correctness/useExhaustiveDependencies: opened again, it is another page
  useEffect(() => {
    if (!owner || !entry || !known || !into.current) return;
    setStopped(false);
    // A view the person already left may not move the window when its answer comes late.
    let here = true;
    const gesture = oneGesture();
    const hand = handWhile(() => here, gesture);
    const reading = reads(owner.id);
    const grants = grantsOf(owner);
    const early = allowedOf(asks.current, reading, grants, ({ method, args }) => ({
      ...args,
      ...(method === NEAR && near !== undefined && { near }),
    }));
    const covers = opening === "until-asked" && Object.keys(early).length > 0;
    const ahead = allAhead(reading, early, OPENS_WITHIN_MS, () => setCovered(false));
    setCovered(covers);
    setBusy(opening !== "own" && !covers);
    const settled = settling(ahead.methods, () => setBusy(false));
    const late = setTimeout(() => {
      setCovered(false);
      setBusy(false);
    }, OPENS_WITHIN_MS);
    const mounted = mountPlugin(
      into.current,
      { id: owner.id, page: "view", entry, hears: owner.hears, near },
      {
        methods: {
          ...settled.methods,
          ...opens(owner.id, () => here, hand),
          ...copies(owner.id, () => here, hand),
          ...saves(
            owner.id,
            () => here,
            hand,
            () => owner.name,
          ),
          ...leaves(
            () => (leaving.current ?? gone.current)(),
            () => here,
          ),
          ...asksTargets(owner, hand),
          ...proposes(owner, hand),
          ...writesAgents(owner, hand),
          ...writesHooks(owner, hand),
          ...importsAgents(owner, hand),
          ...runs(owner, hand),
          ...rounds(owner.id, () => here),
          ...notices(owner.id),
        },
        grants,
        off: owner.off,
        acting: () => here && gesture.recent(),
        hand,
        onActed: gesture.made,
        onStopped: (fault) => {
          if (!here || !fault) return;
          setCovered(false);
          setBusy(false);
          setStopped(true);
        },
      },
    );
    mounted.frame.className = "h-full w-full border-0";
    mounted.frame.addEventListener("load", settled.loaded, { once: true });
    if (ownHeader) focusOnceLoaded(mounted.frame);
    return () => {
      here = false;
      clearTimeout(late);
      settled.stop();
      ahead.stop();
      mounted.stop();
    };
  }, [owner, entry, known, near, ownHeader, opening, times]);

  if (!shown) return null;
  const [title, whose] = viewNames(shown);
  return (
    <section aria-label={shown.item.title} className="relative flex h-full min-h-0 flex-col">
      {ownHeader ? (
        <div
          data-tauri-drag-region
          className="absolute inset-x-0 top-0 z-10 flex h-11 items-center justify-end pr-[120px] pl-4"
        >
          {!official(shown.plugin) && <WhoseView name={shown.plugin.name} />}
        </div>
      ) : (
        <header className="flex items-baseline gap-2 px-6 pt-5 pb-3">
          <h1 className="text-[27px] leading-tight font-semibold -tracking-[0.02em] text-ink">
            {title}
          </h1>
          {whose && <span className="text-[12.5px] text-faint">{whose}</span>}
        </header>
      )}
      {stopped && (
        <div className="flex flex-1 items-center justify-center p-8">
          <div className="max-w-[420px] text-center" role="alert">
            <p className="text-[13px] font-semibold text-ink">
              {fill("pluginViewStopped", shown.plugin.name)}
            </p>
            <button
              type="button"
              onClick={() => setTimes((one) => one + 1)}
              className="mt-4 rounded-[10px] border border-line px-3 py-1.5 text-[12.5px] text-soft hover:bg-hover hover:text-ink"
            >
              {t("pluginViewAgain")}
            </button>
          </div>
        </div>
      )}
      <div className={stopped ? "hidden" : "relative min-h-0 flex-1"}>
        <div ref={into} className="h-full" />
        <ViewLoading
          key={`${owner?.id}/${entry}/${times}`}
          busy={busy}
          waited={waited && opening === "tisty"}
        />
        {covered && opening === "until-asked" && (
          <ViewCover view={shown.item} header={ownHeader} waited={waited} />
        )}
      </div>
    </section>
  );
}
