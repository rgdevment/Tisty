import { useEffect, useRef } from "react";
import { importsAgents } from "./agentsImporting";
import { writesAgents, writesHooks } from "./agentsProposing";
import { mountPlugin } from "./frame";
import { handWhile, oneGesture } from "./gesture";
import { grantsOf, useHosted, viewOf } from "./host";
import { asksTargets } from "./linkedAsking";
import { proposes } from "./linkedProposing";
import { reads } from "./methods";
import { notices } from "./noticing";
import { copies, leaves, opens } from "./opening";
import { runs } from "./processAsking";
import { rounds } from "./rounds";
import { saves } from "./saving";

interface Props {
  readonly plugin?: string;
  readonly view?: string;
  readonly near?: string;
  // A view standing in for one of Tisty's own draws its header too; the window keeps only the strip that moves it.
  readonly ownHeader?: boolean;
  readonly onGone: () => void;
  readonly onLeave?: () => void;
}

export default function PluginStage({
  plugin,
  view,
  near,
  ownHeader = false,
  onGone,
  onLeave,
}: Props) {
  const into = useRef<HTMLDivElement>(null);
  const { plugins, loaded } = useHosted();
  const shown = viewOf(plugins, plugin, view);
  const gone = useRef(onGone);
  gone.current = onGone;
  const leaving = useRef(onLeave);
  leaving.current = onLeave;

  useEffect(() => {
    if (loaded && !shown) gone.current();
  }, [loaded, shown]);

  const owner = shown?.plugin;
  const entry = shown?.item.entry;
  useEffect(() => {
    if (!owner || !entry || !into.current) return;
    // A view the person already left may not move the window when its answer comes late.
    let here = true;
    const gesture = oneGesture();
    const hand = handWhile(() => here, gesture);
    const mounted = mountPlugin(
      into.current,
      { id: owner.id, page: "view", entry, hears: owner.hears, near },
      {
        methods: {
          ...reads(owner.id),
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
        grants: grantsOf(owner),
        off: owner.off,
        acting: () => here && gesture.recent(),
        hand,
        onActed: gesture.made,
      },
    );
    mounted.frame.className = "h-full w-full border-0";
    if (ownHeader) mounted.frame.focus({ preventScroll: true });
    return () => {
      here = false;
      mounted.stop();
    };
  }, [owner, entry, near, ownHeader]);

  if (!shown) return null;
  return (
    <section aria-label={shown.item.title} className="relative flex h-full min-h-0 flex-col">
      {ownHeader ? (
        <div data-tauri-drag-region className="absolute inset-x-0 top-0 h-11" />
      ) : (
        <header className="flex items-baseline gap-2 px-6 pt-5 pb-3">
          <h1 className="text-[21px] font-semibold text-ink">{shown.item.title}</h1>
          <span className="text-[12.5px] text-faint">{shown.plugin.name}</span>
        </header>
      )}
      <div ref={into} className="min-h-0 flex-1" />
    </section>
  );
}
