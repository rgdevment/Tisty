import { useEffect, useRef, useState } from "react";
import { brainNetwork, type Network, type Neuron, OPENED } from "../brainsty";
import { ask } from "../bridge";
import { numbered } from "../format";
import { fill, t } from "../locales";
import { painted } from "../painted";
import { saidPlainly } from "../refusal";
import Brainsty, { type Escaping } from "./Brainsty";
import Glyph from "./Glyph";
import Reading from "./Reading";
import Said from "./Said";

type Read = { network: Network | null } | { failed: string };

// Tisty opens what the person picked, as its own brain view does: a tag shows the tasks that carry it.
export const openedHere = (one: Neuron) => {
  if (one.kind === "doc" || one.kind === "page") void ask("ui.open", { kind: "doc", id: one.id });
  else if (one.kind === "task") void ask("ui.open", { kind: "task", id: one.id });
  else if (one.kind === "tag") void ask("ui.open", { kind: "tag", id: one.title });
};

const leftForGood = () => void ask("ui.leave", {});

interface Props {
  readonly near?: string;
  // What the person left chosen, read beside the network: the drawing waits for both, as it starts from them.
  readonly choices?: Promise<void>;
  readonly onOpen?: (neuron: Neuron) => void;
  readonly onLeave?: () => void;
}

export default function BrainstyView({
  near,
  choices,
  onOpen = openedHere,
  onLeave = leftForGood,
}: Props) {
  const [read, setRead] = useState<Read | null>(null);
  const escaping: Escaping = useRef(null);
  const view = useRef<HTMLElement>(null);
  const leaving = useRef(onLeave);
  leaving.current = onLeave;

  useEffect(() => {
    performance.mark(OPENED);
    let live = true;
    // Tisty keeps the same title and words over this page until it is asked, so they are on screen first.
    void painted()
      .then(() => (live ? brainNetwork(near) : null))
      .then((network) => Promise.resolve(choices).then(() => network))
      .then(
        (network) => live && setRead({ network }),
        (e: unknown) => live && setRead({ failed: saidPlainly(e) }),
      );
    return () => {
      live = false;
    };
  }, [near, choices]);

  useEffect(() => {
    // Heard after the rest of the window, so a menu or a dialog open over the view shuts first.
    const leave = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented || !meantFor(view.current, e.target)) return;
      e.preventDefault();
      if (!escaping.current?.()) leaving.current();
    };
    window.addEventListener("keydown", leave);
    return () => window.removeEventListener("keydown", leave);
  }, []);

  const network = read && "network" in read ? read.network : null;
  const drawn = network !== null && network.nodes.length > 0;
  useEffect(() => {
    if (!drawn) return;
    // Opened from the sidebar, the focus sits on a button the arrows leave alone; the click was in
    // Tisty's window, so the frame would take this focus for the keyboard's and ring it.
    view.current
      ?.querySelector<HTMLElement>("figure[tabindex]")
      ?.focus({ preventScroll: true, focusVisible: false });
  }, [drawn]);

  useEffect(() => {
    const room = view.current;
    if (!room || typeof ResizeObserver === "undefined") return;
    let frame = 0;
    // The panel can change width while the window keeps its own, and sigma redraws only on the window's resize.
    const watching = new ResizeObserver(() => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => window.dispatchEvent(new Event("resize")));
    });
    watching.observe(room);
    return () => {
      cancelAnimationFrame(frame);
      watching.disconnect();
    };
  }, []);

  return (
    <section
      ref={view}
      aria-label={t("brainsty")}
      className="flex min-h-0 min-w-0 flex-col bg-bg text-ink"
    >
      <header
        data-tauri-drag-region
        className="flex h-11 shrink-0 items-center gap-3 border-b border-hair px-4"
      >
        <h1 data-tauri-drag-region className="flex items-center gap-2 text-[13px] font-semibold">
          <Glyph name="network" className="h-4 w-4 text-accent" />
          {t("brainsty")}
        </h1>
        {network && <Counted network={network} />}
      </header>
      <div className="relative min-h-0 flex-1">
        <Inside read={read} onOpen={onOpen} escaping={escaping} />
      </div>
    </section>
  );
}

// Escape typed into a field elsewhere in the window, such as the sidebar's search, belongs there.
const meantFor = (view: HTMLElement | null, target: EventTarget | null): boolean =>
  !(target instanceof Element) ||
  target.closest("input, textarea, select, [contenteditable]") === null ||
  (view?.contains(target) ?? false);

function Inside({
  read,
  onOpen,
  escaping,
}: {
  readonly read: Read | null;
  readonly onOpen: (neuron: Neuron) => void;
  readonly escaping: Escaping;
}) {
  if (read === null) return <Reading />;
  if ("failed" in read) return <Said text={read.failed} urgent />;
  if (read.network === null) return <Said text={t("brainstyNotYet")} />;
  if (read.network.nodes.length === 0) return <Said text={t("brainstyEmpty")} />;
  return (
    <Brainsty
      network={read.network}
      groups={read.network.groups}
      onOpen={onOpen}
      escaping={escaping}
    />
  );
}

function Counted({ network }: { readonly network: Network }) {
  const out = network.leftOut;
  return (
    <p className="flex min-w-0 items-center gap-3 truncate text-[11.5px] text-faint tabular-nums">
      <span>
        {fill("brainstyCounted", numbered(network.nodes.length), numbered(network.edges.length))}
      </span>
      {out && (
        <span title={t("brainstyLeftOutWhy")}>
          {fill("brainstyLeftOut", numbered(out.nodes), numbered(out.edges))}
        </span>
      )}
    </p>
  );
}
