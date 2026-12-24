import { type ReactNode, useEffect, useRef, useState } from "react";
import { fill, t } from "../locales";
import { importsAgents } from "./agentsImporting";
import { writesAgents, writesHooks } from "./agentsProposing";
import { askedAhead } from "./ahead";
import { mountPlugin } from "./frame";
import { handWhile, oneGesture } from "./gesture";
import { BRAIN_PLUGIN, grantsOf, useHosted, viewOf } from "./host";
import { givesTheKeys } from "./keysKept";
import { asksTargets } from "./linkedAsking";
import { proposes } from "./linkedProposing";
import { reads } from "./methods";
import { notices } from "./noticing";
import { copies, leaves, opens } from "./opening";
import { runs } from "./processAsking";
import { rounds } from "./rounds";
import { saves } from "./saving";
import { tellsShut } from "./shut";

// Past it, a view that never asked for its network is seen as it is, with whatever it says.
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

interface Props {
  readonly plugin?: string;
  readonly view?: string;
  readonly near?: string;
  // A view standing in for one of Tisty's own draws its header too; the window keeps only the strip that moves it.
  readonly ownHeader?: boolean;
  // What stands over the brain until its view asks for the network, which it does once it has painted the same.
  readonly opening?: ReactNode;
  readonly onGone: () => void;
  readonly onLeave?: () => void;
}

export default function PluginStage({
  plugin,
  view,
  near,
  ownHeader = false,
  opening,
  onGone,
  onLeave,
}: Props) {
  const into = useRef<HTMLDivElement>(null);
  const [covered, setCovered] = useState(true);
  const [stopped, setStopped] = useState(false);
  const [times, setTimes] = useState(0);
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
  // biome-ignore lint/correctness/useExhaustiveDependencies: opened again, it is another page
  useEffect(() => {
    if (!owner || !entry || !into.current) return;
    setStopped(false);
    // A view the person already left may not move the window when its answer comes late.
    let here = true;
    const gesture = oneGesture();
    const hand = handWhile(() => here, gesture);
    const reading = reads(owner.id);
    const grants = grantsOf(owner);
    // Tisty's own view asks for its network as it opens, so this one waits for no frame to load either.
    const ahead =
      owner.id === BRAIN_PLUGIN && grants.has("links.read")
        ? askedAhead(reading, "links.getNetwork", near === undefined ? {} : { near }, () =>
            setCovered(false),
          )
        : undefined;
    setCovered(ahead !== undefined);
    const late = setTimeout(() => setCovered(false), OPENS_WITHIN_MS);
    const mounted = mountPlugin(
      into.current,
      { id: owner.id, page: "view", entry, hears: owner.hears, near },
      {
        methods: {
          ...(ahead?.methods ?? reading),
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
          setStopped(true);
        },
      },
    );
    mounted.frame.className = "h-full w-full border-0";
    if (ownHeader) focusOnceLoaded(mounted.frame);
    return () => {
      here = false;
      clearTimeout(late);
      ahead?.stop();
      mounted.stop();
    };
  }, [owner, entry, near, ownHeader, times]);

  if (!shown) return null;
  return (
    <section aria-label={shown.item.title} className="relative flex h-full min-h-0 flex-col">
      {ownHeader ? (
        <div data-tauri-drag-region className="absolute inset-x-0 top-0 h-11" />
      ) : (
        <header className="flex items-baseline gap-2 px-6 pt-5 pb-3">
          <h1 className="text-[27px] leading-tight font-semibold -tracking-[0.02em] text-ink">
            {shown.item.title}
          </h1>
          <span className="text-[12.5px] text-faint">{shown.plugin.name}</span>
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
      <div ref={into} className={stopped ? "hidden" : "min-h-0 flex-1"} />
      {covered && opening}
    </section>
  );
}
