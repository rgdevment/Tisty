import { useEffect, useRef } from "react";
import type { CardChangedArgs, CardThing, PluginCardAhead } from "tisty-api";
import { AGENTS_CHANGED } from "../agentsSync";
import { onFocused } from "../api/events";
import { type MountedCard, pluginCardPlace } from "../api/pluginCards";
import { pluginCopy } from "../api/plugins";
import { fill } from "../locales";
import type { Anchor } from "../ui/menuKeys";
import { writesAgents, writesHooks } from "./agentsProposing";
import { type Ahead, allAhead, allowedOf } from "./ahead";
import { sized } from "./blocks";
import { type Bridge, BridgeRefusal, type Method, ungranted } from "./bridge";
import { heightOf, keepHeight } from "./cards";
import { mountPlugin } from "./frame";
import { type Hand, handless, handWhile, oneGesture } from "./gesture";
import { ownPlace } from "./homes";
import { grantsOf, offered, useHosted } from "./host";
import { proposes } from "./linkedProposing";
import { DRAFTS, reads } from "./methods";
import { COPY_METHOD, copies, opens } from "./opening";
import { saidBy } from "./painting";
import { runs, TRY_METHOD } from "./processAsking";

export const CARD_CHANGED = "card.changed";
export const CARD_RESIZE = "card.resize";
export const CARD_OPEN_MENU = "card.openMenu";
export const CARD_COPY_PATH = "card.copyPath";
const CARDS = "ui.cards";
const TOLD_TIMEOUT_MS = 2_000;
export const FRESH_MS = 1_000;
const MENU_GAP = 4;
const TALLEST = 2_400;

interface Props {
  readonly file: string;
  readonly mounted: MountedCard;
  readonly locked: boolean;
  readonly editing: boolean;
  // Rows of Tisty's own lie right above, in the box the card goes on with.
  readonly rowsAbove: boolean;
  // How the files of the document stand: another one, and the card is told to look again.
  readonly stands: string;
  // Keeps the words not saved yet, before a call of the card that writes.
  readonly onBefore: () => Promise<unknown>;
  readonly onWritten: () => void;
  // Every place of the document, by its whole path.
  readonly places: readonly string[];
  readonly onMenu: (place: string, at: Anchor) => void;
  readonly onFailed: () => void;
}

const done = (said: unknown): boolean => (said as { answer?: unknown } | null)?.answer === "done";

const AGENT_PLACE: CardThing = "agent-place";

const pathAsked = (args: unknown): string => {
  const { kind, path } = (args ?? {}) as { kind?: unknown; path?: unknown };
  if (kind !== AGENT_PLACE || typeof path !== "string") throw new BridgeRefusal("invalid");
  return path;
};

const menuAsked = (args: unknown) => {
  const { x, y } = (args ?? {}) as { x?: unknown; y?: unknown };
  if (!Number.isFinite(x) || !Number.isFinite(y)) throw new BridgeRefusal("invalid");
  return { path: pathAsked(args), x: x as number, y: y as number };
};

// Kept within what is seen of the card, so a page never puts a menu of Tisty over something else, or out of sight.
const pointIn = (frame: HTMLElement, x: number, y: number): Anchor => {
  const box = frame.getBoundingClientRect();
  const within = (n: number, from: number, to: number, seen: number) =>
    Math.max(Math.max(from, 0), Math.min(n, to, seen));
  const left = within(box.left + x, box.left, box.right, window.innerWidth);
  const top = within(box.top + y, box.top, box.bottom, window.innerHeight);
  return { x: left, y: top + MENU_GAP, top, right: left };
};

export default function PluginCard(props: Props) {
  const { file, mounted, locked, editing, rowsAbove, stands } = props;
  const into = useRef<HTMLDivElement>(null);
  const owner = useHosted().plugins.find((one) => one.id === mounted.plugin);
  const card = owner && offered(owner).cards?.find((one) => one.id === mounted.card);
  const now = useRef(props);
  now.current = props;
  const told = useRef<CardChangedArgs>({ doc: file, locked, editing, rowsAbove });
  told.current = { doc: file, locked, editing, rowsAbove };
  const bridge = useRef<Bridge | null>(null);
  const ahead = useRef<Ahead | null>(null);
  const runsAs =
    owner &&
    JSON.stringify([
      owner.id,
      owner.print,
      owner.granted,
      owner.off,
      owner.hears,
      ownPlace(owner.id),
    ]);
  const title = card?.title;
  const asksAhead = useRef<readonly PluginCardAhead[]>([]);
  asksAhead.current = card?.ahead ?? [];

  // biome-ignore lint/correctness/useExhaustiveDependencies: another document is another page, though a ref tells it
  useEffect(() => {
    const room = into.current;
    if (!owner || !room) return;
    let here = true;
    const gesture = oneGesture();
    const hand = handWhile(() => here, gesture);
    const whose = { plugin: owner.id, card: mounted.card };
    const stood = (height: number) => {
      room.toggleAttribute("data-empty", height === 0);
      mount.frame.tabIndex = height === 0 ? -1 : 0;
    };
    const size = sized(() => mount.frame, undefined, 0, TALLEST);
    // What a call writes is judged on what is on disk, so the words not saved yet go there first.
    const kept = () => {
      ahead.current?.stop();
      return now.current.onBefore().catch(() => {
        throw new BridgeRefusal("failed");
      });
    };
    const asking: Hand = {
      ...hand,
      claimToAsk: async () => {
        const claim = await hand.claimToAsk();
        if (claim) await kept();
        return claim;
      },
    };
    const methods: Record<string, Method> = {
      ...reads(owner.id),
      ...opens(owner.id, () => here, hand),
      ...copies(owner.id, () => here, hand),
    };
    for (const name of Object.keys(DRAFTS)) {
      const method = methods[name];
      methods[name] = { ...method, run: (...asked) => kept().then(() => method.run(...asked)) };
    }
    const asks = {
      ...proposes(owner, asking),
      ...writesAgents(owner, asking),
      ...writesHooks(owner, asking),
    };
    // A try writes nothing, so what the card shows still stands after it.
    methods[TRY_METHOD] = runs(owner, asking)[TRY_METHOD];
    for (const [name, method] of Object.entries(asks))
      methods[name] = {
        ...method,
        run: async (...asked) => {
          const said = await method.run(...asked);
          if (here && done(said)) now.current.onWritten();
          return said;
        },
      };
    methods[CARD_RESIZE] = {
      permission: CARDS,
      run: async (args) => {
        const sized = await size(args);
        const height = Number.parseFloat(mount.frame.style.height) || 0;
        stood(height);
        keepHeight(whose, file, height);
        return sized;
      },
    };
    const pressed = async (at: string): Promise<string> => {
      const claim = await hand.claim();
      if (!claim) throw handless();
      const place = await pluginCardPlace(at, now.current.places);
      if (place === null) throw new BridgeRefusal("missing");
      if (!claim()) throw handless();
      return place;
    };
    methods[CARD_COPY_PATH] = {
      permission: CARDS,
      run: async (args) => {
        const asked = pathAsked(args);
        if (!grants.has(COPY_METHOD))
          throw new BridgeRefusal("denied", { data: { lacks: ungranted(COPY_METHOD, owner.off) } });
        const place = await pressed(asked);
        await pluginCopy(owner.id, { text: place }).catch((error: unknown) => {
          throw saidBy(error);
        });
        return null;
      },
    };
    methods[CARD_OPEN_MENU] = {
      permission: CARDS,
      run: async (args) => {
        const { path, x, y } = menuAsked(args);
        const place = await pressed(path);
        now.current.onMenu(place, pointIn(mount.frame, x, y));
        return null;
      },
    };
    const grants = grantsOf(owner);
    const allowed = allowedOf(asksAhead.current, methods, grants, () => ({ id: file }));
    const early = allAhead(methods, allowed, FRESH_MS);
    ahead.current = early;
    const mount = mountPlugin(
      room,
      { id: owner.id, page: "card", entry: mounted.entry, hears: owner.hears, card: told.current },
      {
        methods: early.methods,
        grants,
        off: owner.off,
        acting: () => here && gesture.recent(),
        hand,
        onActed: gesture.made,
        onStopped: () => {
          if (here) now.current.onFailed();
        },
      },
    );
    const { frame } = mount;
    const last = heightOf(whose, file);
    frame.className = "block w-full border-0";
    frame.style.height = `${last}px`;
    stood(last);
    bridge.current = mount.bridge;
    return () => {
      here = false;
      bridge.current = null;
      ahead.current = null;
      early.stop();
      mount.stop();
    };
  }, [runsAs, mounted.card, mounted.entry, file]);

  useEffect(() => {
    const frame = into.current?.querySelector("iframe");
    if (frame && title) frame.title = title;
  }, [title, runsAs, mounted.card, mounted.entry, file]);

  const first = useRef(true);
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    ahead.current?.stop();
    tell(bridge.current, told.current);
  }, [locked, editing, rowsAbove, stands]);

  useEffect(() => {
    const again = () => {
      ahead.current?.stop();
      tell(bridge.current, told.current);
    };
    window.addEventListener(AGENTS_CHANGED, again);
    // What an assistant used, or ran, changes with no event of Tisty's. The window's own focus, and not the page's,
    // which also comes each time it moves out of the card.
    const back = onFocused(again);
    return () => {
      window.removeEventListener(AGENTS_CHANGED, again);
      void back.then((off) => off()).catch(() => undefined);
    };
  }, []);

  if (!owner) return null;
  return (
    <div
      ref={into}
      data-card={mounted.card}
      data-empty=""
      className={rowsAbove ? "" : "mt-3 data-[empty]:mt-0"}
    />
  );
}

/** Whose card it is, right over it and also when it says nothing: it stands where Tisty's own would. */
export function CardBy({ mounted }: { readonly mounted: MountedCard }) {
  const owner = useHosted().plugins.find((one) => one.id === mounted.plugin);
  if (mounted.official || !owner) return null;
  return (
    <p data-card-by className="mt-3 text-[11.5px] text-faint">
      {fill("pluginSheetBy", owner.name)}
    </p>
  );
}

function tell(bridge: Bridge | null, told: CardChangedArgs) {
  if (bridge && !bridge.stopped)
    void bridge.call(CARD_CHANGED, told, TOLD_TIMEOUT_MS).catch(() => undefined);
}
