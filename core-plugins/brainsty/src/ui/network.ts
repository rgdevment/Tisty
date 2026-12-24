import { made, place, say } from "../../sdk/draw.ts";
import { modKey } from "../../sdk/keys.ts";
import { pictured } from "../core/files.ts";
import type { Named, Network } from "../core/network.ts";
import { type Looking, type Seeing, seeing } from "../core/seeing.ts";
import { EVERYTHING } from "../core/sifting.ts";
import { t } from "../words/index.ts";
import { cardPanel, type Picked } from "./card.ts";
import { cornerPanel } from "./corner.ts";
import { finderPanel } from "./finder.ts";
import { following } from "./graph/following.ts";
import { type Drawn, graphOn } from "./graph/graph.ts";
import type { Motions } from "./graph/living.ts";
import { followTheme } from "./graph/theming.ts";
import type { Hands } from "./hands.ts";
import { letterOf } from "./keys.ts";

export const OPENED = "brainsty-opened";

export interface NetworkPanel {
  readonly element: HTMLElement;
  redraw(): void;
  /** Takes the names and colours the folders and lists have now, without laying the network out again. */
  regroup(now: readonly Named[]): void;
  /** Lets go of the search, or else of the picked node, and says whether there was anything to let go of. */
  letGo(): boolean;
  focus(): void;
  close(): void;
}

export interface State extends Looking {
  readonly motions: Motions;
  readonly costShown: boolean;
}

const openedAt = (): number => {
  const mark = performance.getEntriesByName(OPENED).at(-1);
  performance.clearMarks(OPENED);
  return mark?.startTime ?? performance.now();
};

const atFirst = ({ kept }: Hands): State => ({
  picked: null,
  query: "",
  sift: EVERYTHING,
  motions: { travel: kept("travellers"), spin: kept("turning") },
  agentsShown: kept("agents"),
  costShown: false,
});

function pickedIn({ nodes }: Network, seen: Seeing, now: State, node: number): Picked {
  const neuron = nodes[node];
  return {
    neuron,
    ties: seen.ties(node),
    tied: seen.tied(node),
    zone: neuron.group ? seen.groupOf(neuron.group)?.name : undefined,
    alike: seen.alike(now).map((guess) => ({ ...guess, neuron: nodes[guess.node] })),
    users: seen.users(node, now),
    nodeOf: seen.nodeOf,
  };
}

const drawnBy = (now: State, seen: Seeing, hands: Hands): Drawn => ({
  hueOf: (group) => (group ? (seen.groupOf(group)?.color ?? undefined) : undefined),
  isOutside: seen.isAgents,
  pictures: { shows: pictured, urlOf: hands.pictureOf },
  guesses: now.sift.alike,
  motions: now.motions,
  openedAt: openedAt(),
});

// Shows and hides what a frame costs.
const costKey = (event: KeyboardEvent): boolean =>
  modKey(event) && event.shiftKey && letterOf(event) === "m";

/** The network and all that lies over it: the search, the filters, the card of what is picked and the legend. */
export function networkPanel(into: Element, network: Network, hands: Hands): NetworkPanel {
  const { nodes } = network;
  const seen = seeing(network);
  let state = atFirst(hands);

  const change = (next: Partial<State>) => {
    state = { ...state, ...next };
    if (state.picked !== null && seen.hidden(state)[state.picked]) {
      state = { ...state, picked: null };
    }
    draw();
    follow(state);
  };
  const letPickedGo = () => change({ picked: null });
  // The arrows walk the network from the network itself, so the search hands the focus back once it is done.
  const choose = (node: number) => {
    change({ query: "", picked: node });
    graph.focus(node);
    canvas.focus();
  };

  const canvas = made("figure", { className: "network", tabIndex: 0 });
  const keys = made("p", { className: "keys" });
  const element = made("div", { className: "brain" });
  const card = cardPanel(hands, { pick: choose, close: letPickedGo });
  const finder = finderPanel(network, seen.tags, {
    ask: (query) => change({ query }),
    choose,
    sift: (sift) => change({ sift }),
    showAgents(agentsShown) {
      hands.keep("agents", agentsShown);
      change({ agentsShown });
    },
  });
  const turned = (motions: Motions) => {
    const was = state.motions;
    if (motions.travel !== was.travel) hands.keep("travellers", motions.travel);
    if (motions.spin !== was.spin) hands.keep("turning", motions.spin);
    change({ motions });
  };
  const corner = cornerPanel(hands, () => graph.cost(), turned);

  function draw() {
    const { picked, query, sift, motions, agentsShown, costShown } = state;
    canvas.ariaLabel = t("brainstyNetwork");
    say(keys, t("brainstyKeys"));
    if (picked === null) card.forget();
    place(element, [
      canvas,
      finder.draw({
        query,
        hits: seen.hits(state),
        sift,
        agentsShown: seen.hasAgents ? agentsShown : null,
      }),
      picked === null ? null : card.draw(pickedIn(network, seen, state, picked)),
      corner.draw({ network, groups: seen.groups(state), motions, costShown }),
      keys,
    ]);
  }

  into.append(element);
  draw();
  const graph = graphOn(canvas, network, drawnBy(state, seen, hands), {
    picked: () => state.picked,
    hidden: () => seen.hidden(state),
    pick: (picked) => change({ picked }),
    clear: letPickedGo,
    open: (node) => hands.open(nodes[node]),
    find: () => finder.focus(),
  });
  const follow = following(graph, seen);
  follow(state);

  const repaint = () => {
    graph.recolour();
    draw();
  };
  const unfollow = followTheme(repaint);
  const showCost = (event: KeyboardEvent) => {
    if (!costKey(event)) return;
    event.preventDefault();
    change({ costShown: !state.costShown });
  };
  window.addEventListener("keydown", showCost);

  return {
    element,
    redraw: draw,
    regroup(now) {
      if (seen.regroup(now)) repaint();
    },
    letGo() {
      if (state.query || finder.holdsFocus()) {
        change({ query: "" });
        canvas.focus();
      } else if (state.picked !== null) letPickedGo();
      else return false;
      return true;
    },
    // The click was in Tisty's window, so the frame would take this focus for the keyboard's and ring it.
    focus: () => canvas.focus({ preventScroll: true, focusVisible: false } as FocusOptions),
    close() {
      window.removeEventListener("keydown", showCost);
      unfollow();
      corner.close();
      graph.stop();
      element.remove();
    },
  };
}
