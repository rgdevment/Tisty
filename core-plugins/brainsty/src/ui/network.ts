import { made, place, say } from "../../sdk/draw.ts";
import { pictured } from "../core/files.ts";
import { groupsKey } from "../core/grouping.ts";
import { alikeOf } from "../core/guessing.ts";
import type { Group, Network, Neuron } from "../core/network.ts";
import { remembered } from "../core/remembered.ts";
import { EVERYTHING, found, hiddenBy, type Sift } from "../core/sifting.ts";
import { tiesAt, usersOf } from "../core/ties.ts";
import { t } from "../words/index.ts";
import { cardPanel } from "./card.ts";
import { cornerPanel } from "./corner.ts";
import { finderPanel } from "./finder.ts";
import { type Drawn, graphOn } from "./graph/graph.ts";
import type { Motions } from "./graph/living.ts";
import { degreesOf } from "./graph/looks.ts";
import { followTheme } from "./graph/theming.ts";
import type { Hands } from "./hands.ts";
import { letterOf, modKey } from "./keys.ts";

export const TRAVEL = "tisty.brainstyTravellers";
export const SPIN = "tisty.brainstySpin";
export const AGENTS = "tisty.brainstyAgents";
export const OPENED = "brainsty-opened";

const NONE: ReadonlySet<string> = new Set();

export interface NetworkPanel {
  readonly element: HTMLElement;
  redraw(): void;
  /** Takes the groups as they are now: one painted another colour shows at once. */
  regroup(groups: readonly Group[]): void;
  /** Lets go of the search, or else of the picked node, and says whether there was anything to let go of. */
  letGo(): boolean;
  focus(): void;
  close(): void;
}

interface State {
  readonly picked: number | null;
  readonly query: string;
  readonly sift: Sift;
  readonly motions: Motions;
  readonly agentsShown: boolean;
  readonly costShown: boolean;
  readonly groups: readonly Group[];
}

const agentsIn = (groups: readonly Group[]): ReadonlySet<string> =>
  new Set(groups.filter((one) => one.agents).map((one) => one.id));

const openedAt = (): number => {
  const mark = performance.getEntriesByName(OPENED).at(-1);
  performance.clearMarks(OPENED);
  return mark?.startTime ?? performance.now();
};

/** The network and all that lies over it: the search, the filters, the card of what is picked and the legend. */
export function networkPanel(into: Element, network: Network, hands: Hands): NetworkPanel {
  const { nodes, edges } = network;
  const degrees = degreesOf(nodes.length, edges);
  const indexOf = new Map(nodes.map((one, node) => [one.id, node]));
  const tags = nodes
    .flatMap((one, node) => (one.kind === "tag" ? [node] : []))
    .sort((one, other) => degrees[other] - degrees[one]);

  let state: State = {
    picked: null,
    query: "",
    sift: EVERYTHING,
    // Both come on until the person turns one off in the legend, whatever the system says of motion.
    motions: { travel: hands.kept(TRAVEL) !== "off", spin: hands.kept(SPIN) !== "off" },
    agentsShown: hands.kept(AGENTS) === "shown",
    costShown: false,
    groups: network.groups,
  };

  const agentsOf = remembered(agentsIn);
  const groupsById = remembered(
    (groups: readonly Group[]) => new Map(groups.map((one) => [one.id, one])),
  );
  const groupOf = (id: string) => groupsById(state.groups).get(id);
  const shownGroups = remembered((groups: readonly Group[], all: boolean) =>
    all ? groups : groups.filter((one) => !one.agents),
  );
  const hiddenOf = remembered((sift: Sift, leftOut: ReadonlySet<string>) =>
    hiddenBy(network, sift, new Date(), leftOut),
  );
  const hitsOf = remembered((query: string, hidden: readonly boolean[]) =>
    found(network, query, hidden),
  );
  const alikeTo = remembered((picked: number | null, hidden: readonly boolean[], shown: boolean) =>
    picked === null || !shown ? [] : alikeOf(network, picked, hidden),
  );
  const tiedTo = remembered((picked: number) => tiesAt(edges, picked));
  const usersNow = remembered((picked: number, hidden: readonly boolean[]) =>
    nodes[picked].kind === "file" ? usersOf(network, picked, hidden) : [],
  );
  const hiddenNow = () => hiddenOf(state.sift, state.agentsShown ? NONE : agentsOf(state.groups));
  const alikeNow = () => alikeTo(state.picked, hiddenNow(), state.sift.alike);

  const change = (next: Partial<State>) => {
    state = { ...state, ...next };
    const hidden = hiddenNow();
    if (state.picked !== null && hidden[state.picked]) state = { ...state, picked: null };
    draw();
    follow();
  };
  // The arrows walk the network from the network itself, so the search hands the focus back once it is done.
  const choose = (node: number) => {
    change({ query: "", picked: node });
    graph.focus(node);
    canvas.focus();
  };
  const letPickedGo = () => change({ picked: null });

  const canvas = made("figure", { className: "network", tabIndex: 0 });
  const finder = finderPanel(network, tags, {
    ask: (query) => change({ query }),
    choose,
    sift: (sift) => change({ sift }),
    showAgents: (shown) => {
      hands.keep(AGENTS, shown ? "shown" : null);
      change({ agentsShown: shown });
    },
  });
  const card = cardPanel(hands, { pick: choose, close: letPickedGo });
  const corner = cornerPanel(
    hands,
    () => graph.cost(),
    (motions) => {
      hands.keep(TRAVEL, motions.travel ? null : "off");
      hands.keep(SPIN, motions.spin ? null : "off");
      change({ motions });
    },
  );
  const keys = made("p", { className: "keys" });
  const element = made("div", { className: "brain" });

  const cardOf = (one: Neuron, picked: number, hidden: readonly boolean[]) =>
    card.draw({
      neuron: one,
      ties: degrees[picked],
      tied: tiedTo(picked),
      zone: one.group ? groupOf(one.group)?.name : undefined,
      alike: alikeNow().map((guess) => ({ ...guess, neuron: nodes[guess.node] })),
      users: usersNow(picked, hidden),
      nodeOf: (id) => indexOf.get(id),
    });

  function draw() {
    const { picked, query, sift, motions, agentsShown, costShown, groups } = state;
    const hidden = hiddenNow();
    const theirs = agentsOf(groups);
    const hasAgents = nodes.some((one) => one.group !== null && theirs.has(one.group));
    canvas.ariaLabel = t("brainstyNetwork");
    say(keys, t("brainstyKeys"));
    if (picked === null) card.forget();
    place(element, [
      canvas,
      finder.draw({
        query,
        hits: hitsOf(query, hidden),
        sift,
        agentsShown: hasAgents ? agentsShown : null,
      }),
      picked === null ? null : cardOf(nodes[picked], picked, hidden),
      corner.draw({ network, groups: shownGroups(groups, agentsShown), motions, costShown }),
      keys,
    ]);
  }

  const how: Drawn = {
    hueOf: (group) => (group ? (groupOf(group)?.color ?? undefined) : undefined),
    isOutside: (group) => agentsOf(state.groups).has(group),
    pictures: { shows: pictured, urlOf: hands.pictureOf },
    guesses: state.sift.alike,
    motions: state.motions,
    openedAt: openedAt(),
  };
  into.append(element);
  draw();
  const graph = graphOn(canvas, network, how, {
    picked: () => state.picked,
    hidden: hiddenNow,
    pick: (picked) => change({ picked }),
    clear: letPickedGo,
    open: (node) => hands.open(nodes[node]),
    find: () => finder.focus(),
  });

  // The graph is told only what changed since it was last told.
  const hide = remembered(graph.hide);
  const light = remembered((picked: number | null, alike: ReturnType<typeof alikeNow>) =>
    graph.light(
      picked,
      alike.map((one) => one.node),
    ),
  );
  const guess = remembered(graph.showGuesses);
  const move = remembered(graph.move);
  let paintedBy = groupsKey(state.groups);
  function follow() {
    const { picked, sift, motions } = state;
    hide(hiddenNow());
    light(picked, alikeNow());
    guess(sift.alike);
    move(motions.travel, motions.spin);
  }
  follow();

  const unfollow = followTheme(() => {
    graph.recolour();
    draw();
  });
  const showCost = (event: KeyboardEvent) => {
    if (!(modKey(event) && event.shiftKey && letterOf(event) === "m")) return;
    event.preventDefault();
    change({ costShown: !state.costShown });
  };
  window.addEventListener("keydown", showCost);

  return {
    element,
    redraw: draw,
    regroup(groups) {
      change({ groups });
      const looks = groupsKey(groups);
      if (looks === paintedBy) return;
      paintedBy = looks;
      graph.recolour();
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
