import { useEffect, useRef, useState } from "react";
import type { PluginAhead } from "tisty-api";
import { importsAgents } from "./agentsImporting";
import { writesAgents, writesHooks } from "./agentsProposing";
import { allAhead } from "./ahead";
import type { Grants, Methods } from "./bridge";
import { mountPlugin } from "./frame";
import { handWhile, oneGesture } from "./gesture";
import { grantsOf, useHosted, viewNames, viewOf } from "./host";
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
    if (now === from || now === page.body) frame.focus({ preventScroll: true });
  };
  frame.addEventListener("load", loaded, { once: true });
};

const NEAR = "links.getNetwork";

// What the person did not allow is not asked ahead, and the page hears why when it asks.
const allowedOf = (
  asks: readonly PluginAhead[],
  methods: Methods,
  grants: Grants,
  near: string | undefined,
): Record<string, unknown> => {
  const may = (permission?: string) => permission !== undefined && grants.has(permission);
  return Object.fromEntries(
    asks
      .filter(({ method }) => may(methods[method]?.permission) || may(methods[method]?.beside))
      .map(({ method, args }) => [
        method,
        { ...args, ...(method === NEAR && near !== undefined && { near }) },
      ]),
  );
};

interface Props {
  readonly plugin?: string;
  readonly view?: string;
  readonly near?: string;
  // Whether the person was already seeing a wait before the view was known.
  readonly waited?: boolean;
  readonly onGone: () => void;
  readonly onLeave?: () => void;
}

export default function PluginStage({
  plugin,
  view,
  near,
  waited = false,
  onGone,
  onLeave,
}: Props) {
  const into = useRef<HTMLDivElement>(null);
  const [covered, setCovered] = useState(true);
  const [busy, setBusy] = useState(true);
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

  const owner = shown?.plugin;
  const entry = shown?.item.entry;
  const ownHeader = shown?.item.header === "own";
  const opening = shown?.item.opening ?? "tisty";
  const asks = useRef<readonly PluginAhead[]>([]);
  asks.current = shown?.item.ahead ?? [];
  useEffect(() => {
    if (!owner || !entry || !into.current) return;
    // A view the person already left may not move the window when its answer comes late.
    let here = true;
    const gesture = oneGesture();
    const hand = handWhile(() => here, gesture);
    const reading = reads(owner.id);
    const grants = grantsOf(owner);
    const early = allowedOf(asks.current, reading, grants, near);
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
  }, [owner, entry, near, ownHeader, opening]);

  if (!shown) return null;
  const [title, whose] = viewNames(shown);
  return (
    <section aria-label={shown.item.title} className="relative flex h-full min-h-0 flex-col">
      {ownHeader ? (
        <div data-tauri-drag-region className="absolute inset-x-0 top-0 z-10 h-11" />
      ) : (
        <header className="flex items-baseline gap-2 px-6 pt-5 pb-3">
          <h1 className="text-[27px] leading-tight font-semibold -tracking-[0.02em] text-ink">
            {title}
          </h1>
          {whose && <span className="text-[12.5px] text-faint">{whose}</span>}
        </header>
      )}
      <div className="relative min-h-0 flex-1">
        <div ref={into} className="h-full" />
        <ViewLoading key={`${owner}/${entry}`} busy={busy} waited={waited && opening === "tisty"} />
        {covered && opening === "until-asked" && (
          <ViewCover view={shown.item} header={ownHeader} waited={waited} />
        )}
      </div>
    </section>
  );
}
