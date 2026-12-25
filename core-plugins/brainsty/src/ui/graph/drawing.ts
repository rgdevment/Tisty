import Graph from "graphology";
import Sigma, { DEFAULT_STYLES } from "sigma";
import {
  layerDashed,
  layerFill,
  layerPlain,
  pathLine,
  sdfCircle,
  sdfSquare,
} from "sigma/rendering";
import type { Point } from "../../core/moving.ts";
import { type Network, TIES } from "../../core/network.ts";
import type { Spots } from "../../core/settling.ts";
import { degreesOf } from "../../core/ties.ts";
import {
  allTitles,
  bigTitles,
  iconsShown,
  lerp,
  lineDetail,
  quantized,
  roomFor,
  zoomOf,
} from "../../core/zoom.ts";
import { spinning, type Turn } from "./globe.ts";
import {
  bigOnes,
  crowding,
  DASH,
  type LineLook,
  lineLook,
  nodeLook,
  OUTSIDE,
  type Palette,
  rgba,
} from "./looks.ts";

export type HueOf = (group?: string | null) => string | undefined;

export interface Drawing {
  place: (spots: Spots) => void;
  retheme: (palette: Palette) => void;
  zoom: () => number;
  toScreen: (point: Point) => Point;
  toGraph: (point: Point) => Point;
  nodeOnScreen: (node: number) => Point | undefined;
  onFrame: (listener: () => void) => () => void;
  redraw: () => void;
  beforeFrame: (listener: () => void) => () => void;
  light: (nodes: ReadonlySet<number> | null, picked?: number | null) => void;
  hide: (hidden: readonly boolean[]) => void;
  beside: (node: number) => number[];
  heed: (hands: Hands) => () => void;
  focus: (node: number) => void;
  turn: (turn: Turn | null) => void;
  turned: () => boolean;
  kill: () => void;
}

export interface Hands {
  pick: (node: number) => void;
  open: (node: number) => void;
  clear: () => void;
}

interface Seen {
  zoom: number;
  hasHighlighted: boolean;
}

interface Lit {
  isHovered?: boolean;
  isHighlighted?: boolean;
  isPicked?: boolean;
}

interface Line {
  tone: string;
  alpha: number;
  size: number;
  gap: number;
}

const CLEAR = "rgba(0, 0, 0, 0)";
const FOCUS_RATIO = 0.12;
const PICK_PX = 10;
const FAR_SHARE = 0.35;
const DIM = 0.12;

const lineAttributes = (look: LineLook, quiet = false): Line => ({
  tone: look.tone,
  alpha: quiet ? look.alpha * OUTSIDE.lines : look.alpha,
  size: look.size,
  gap: look.gap,
});

const lineColour = (line: Line, zoom: number): string =>
  rgba(line.tone, lerp(line.alpha * FAR_SHARE, line.alpha, lineDetail(zoom)));

const dashed = (line: Line, zoom: number): boolean => line.gap > 0 && lineDetail(zoom) >= 0.5;

const titleShown = (big: boolean, zoom: number): number =>
  big ? Math.max(bigTitles(zoom), allTitles(zoom)) : allTitles(zoom);

const split = <T>(all: readonly T[], test: (one: T) => boolean): [T[], T[]] => {
  const yes: T[] = [];
  const no: T[] = [];
  for (const one of all) (test(one) ? yes : no).push(one);
  return [yes, no];
};

export function drawNetwork(
  container: HTMLElement,
  network: Network,
  spots: Spots,
  hueOf: HueOf,
  palette: Palette,
  font: string,
  outside: (group?: string | null) => boolean = () => false,
): Drawing {
  const graph = new Graph({ type: "directed", multi: true });
  const seen = { palette };
  const degrees = degreesOf(network.nodes.length, network.edges);
  const big = bigOnes(degrees);
  const shrink = crowding(network.nodes.length);
  const quiet = (from: number, to: number): boolean =>
    outside(network.nodes[from]?.group) || outside(network.nodes[to]?.group);
  const looked = (n: number, colours: Palette) => {
    const one = network.nodes[n];
    const look = nodeLook(one, hueOf(one.group), colours, degrees[n], outside(one.group));
    return { ...look, size: look.size * shrink };
  };
  network.nodes.forEach((one, n) => {
    graph.addNode(String(n), {
      x: spots.x[n],
      y: spots.y[n],
      label: one.kind === "tag" ? `#${one.title}` : one.title,
      big: big[n],
      ...looked(n, palette),
    });
  });
  for (const [from, to, code] of network.edges) {
    const tie = TIES[code];
    if (tie)
      graph.addEdge(String(from), String(to), {
        tie,
        quiet: quiet(from, to),
        ...lineAttributes(lineLook(tie, palette), quiet(from, to)),
      });
  }
  const sigma = new Sigma(graph, container, {
    customGraphState: { zoom: 0 },
    customNodeState: { isPicked: false },
    primitives: {
      nodes: { shapes: [sdfCircle(), sdfSquare()], layers: [layerFill()] },
      edges: {
        paths: [pathLine()],
        variables: {
          solid: { type: "color", default: CLEAR },
          gap: { type: "number", default: 0 },
        },
        layers: [
          layerPlain({ color: { attribute: "solid" } }),
          layerDashed({ dashSize: { value: DASH }, gapSize: { attribute: "gap", default: 0 } }),
        ],
      },
    },
    styles: {
      nodes: [
        DEFAULT_STYLES.nodes,
        {
          shape: { attribute: "shape", defaultValue: "circle" },
          size: (at, _state, shared: Seen) => roomFor(Number(at.size), shared.zoom),
          labelFont: font,
          // sigma backs a hovered or picked node and its title in white, where a light title vanishes.
          backdropColor: () => seen.palette.bg,
          // Up close the node is its icon alone, drawn over it in the same colour, so its plain shape fades away.
          color: (at, state: Lit, shared: Seen) =>
            rgba(
              String(at.color),
              (shared.hasHighlighted && !state.isHighlighted ? DIM : 1) *
                (1 - iconsShown(shared.zoom)),
            ),
          labelVisibility: (at, state: Lit, shared: Seen) => {
            if (state.isHovered || state.isPicked) return "visible";
            // Forced titles skip sigma's grid, so a crowd of neighbours would print over each other.
            if (state.isHighlighted) return "auto";
            if (shared.hasHighlighted) return "hidden";
            return titleShown(Boolean(at.big), shared.zoom) > 0 ? "auto" : "hidden";
          },
          labelColor: (at, _state, shared: Seen) =>
            rgba(seen.palette.ink, titleShown(Boolean(at.big), shared.zoom) || 1),
        },
      ],
      edges: [
        DEFAULT_STYLES.edges,
        {
          color: (at, state: Lit, shared: Seen) =>
            shared.hasHighlighted && !state.isHighlighted
              ? rgba((at as Line).tone, (at as Line).alpha * DIM)
              : lineColour(at as Line, shared.zoom),
          size: (at, _state, shared: Seen) =>
            lerp((at as Line).size * 0.6, (at as Line).size, lineDetail(shared.zoom)),
          solid: (at, _state, shared: Seen) =>
            dashed(at as Line, shared.zoom) ? CLEAR : lineColour(at as Line, shared.zoom),
          gap: (at, _state, shared: Seen) =>
            dashed(at as Line, shared.zoom) ? (at as Line).gap : 0,
        },
      ],
    },
    // In pixels: measured in the layout's units, a small network that fills the window draws its nodes huge.
    settings: {
      hideEdgesOnMove: true,
      labelRenderedSizeThreshold: 1,
      allowInvalidContainer: true,
      itemSizesReference: "screen",
    },
  });
  const camera = sigma.getCamera();
  let gone = new Set<string>();
  const spin = spinning(sigma, () => graph.nodes());
  let zoom = quantized(zoomOf(camera.ratio));
  sigma.setGraphState({ zoom });
  const zoomed = () => {
    const next = quantized(zoomOf(camera.ratio));
    if (next === zoom) return;
    zoom = next;
    sigma.setGraphState({ zoom });
  };
  camera.on("updated", zoomed);
  // sigma frames a node's place only as it draws, so until then the camera would fly off the network.
  let framed = false;
  let waiting: (() => void) | null = null;
  const drew = () => {
    framed = true;
    spin.drew();
    const look = waiting;
    waiting = null;
    look?.();
  };
  const onceFramed = (look: () => void) => {
    if (framed) look();
    else waiting = look;
  };
  sigma.on("afterRender", drew);
  const whole = (said: { preventSigmaDefault: () => void }) => {
    said.preventSigmaDefault();
    void camera.reset({ duration: 400 });
  };
  sigma.on("doubleClickStage", whole);
  sigma.scheduleRender();
  const lit: { nodes: string[]; edges: string[]; picked: string[] } = {
    nodes: [],
    edges: [],
    picked: [],
  };
  return {
    place: ({ x, y }) => {
      if (x.length !== graph.order) return;
      framed = false;
      spin.moved();
      graph.updateEachNodeAttributes(
        (key, at) => {
          const n = Number(key);
          return { ...at, x: x[n], y: y[n] };
        },
        { attributes: ["x", "y"] },
      );
    },
    retheme: (next) => {
      seen.palette = next;
      graph.updateEachNodeAttributes((key, at) => ({ ...at, ...looked(Number(key), next) }));
      graph.updateEachEdgeAttributes((_, at) => ({
        ...at,
        ...lineAttributes(lineLook(at.tie, next), Boolean(at.quiet)),
      }));
      sigma.refresh();
    },
    zoom: () => zoom,
    toScreen: ([x, y]) => {
      const at = sigma.graphToViewport({ x, y });
      return [at.x, at.y];
    },
    toGraph: ([x, y]) => {
      const at = sigma.viewportToGraph({ x, y });
      return [at.x, at.y];
    },
    nodeOnScreen: (node) => {
      const key = String(node);
      if (!graph.hasNode(key)) return undefined;
      if (spin.turned()) {
        const spun = spin.framed(key);
        if (!spun) return undefined;
        const at = sigma.framedGraphToViewport(spun);
        return [at.x, at.y];
      }
      const at = sigma.graphToViewport({
        x: graph.getNodeAttribute(key, "x"),
        y: graph.getNodeAttribute(key, "y"),
      });
      return [at.x, at.y];
    },
    redraw: () => sigma.scheduleRender(),
    onFrame: (listener) => {
      sigma.on("afterRender", listener);
      return () => sigma.off("afterRender", listener);
    },
    beforeFrame: (listener) => {
      sigma.on("beforeRender", listener);
      return () => sigma.off("beforeRender", listener);
    },
    light: (nodes, picked = null) => {
      sigma.setNodesState(lit.picked, { isPicked: false });
      lit.picked = picked !== null && graph.hasNode(String(picked)) ? [String(picked)] : [];
      sigma.setNodesState(lit.picked, { isPicked: true });
      sigma.setNodesState(lit.nodes, { isHighlighted: false });
      sigma.setEdgesState(lit.edges, { isHighlighted: false });
      lit.nodes = nodes ? [...nodes].map(String).filter((key) => graph.hasNode(key)) : [];
      lit.edges = nodes
        ? graph.filterEdges((_, __, from, to) => nodes.has(Number(from)) && nodes.has(Number(to)))
        : [];
      sigma.setNodesState(lit.nodes, { isHighlighted: true });
      sigma.setEdgesState(lit.edges, { isHighlighted: true });
      sigma.setGraphState({ hasHighlighted: lit.nodes.length > 0 });
    },
    hide: (hidden) => {
      const [hiding, kept] = split(graph.nodes(), (key) => Boolean(hidden[Number(key)]));
      gone = new Set(hiding);
      sigma.setNodesState(hiding, { isHidden: true });
      sigma.setNodesState(kept, { isHidden: false });
      const [cut, whole] = split(graph.edges(), (edge) =>
        graph.extremities(edge).some((key) => hidden[Number(key)]),
      );
      sigma.setEdgesState(cut, { isHidden: true });
      sigma.setEdgesState(whole, { isHidden: false });
    },
    beside: (node) =>
      graph.hasNode(String(node)) ? graph.neighbors(String(node)).map(Number) : [],
    heed: (hands) => {
      // With no order by depth on the turned globe, a node behind can be drawn over the one in front.
      const frontmost = (node: string, at?: { x: number; y: number }): number => {
        if (!at || !spin.turned()) return Number(node);
        let best = node;
        let nearest = spin.nearness(node);
        for (const key of graph.nodes()) {
          if (gone.has(key)) continue;
          const shown = spin.framed(key);
          if (!shown) continue;
          const spot = sigma.framedGraphToViewport(shown);
          if (Math.abs(spot.x - at.x) > PICK_PX || Math.abs(spot.y - at.y) > PICK_PX) continue;
          const near = spin.nearness(key);
          if (near > nearest) [best, nearest] = [key, near];
        }
        return Number(best);
      };
      const picked = (said: { node: string; event?: { x: number; y: number } }) =>
        hands.pick(frontmost(said.node, said.event));
      const opened = (said: {
        node: string;
        event?: { x: number; y: number };
        preventSigmaDefault: () => void;
      }) => {
        said.preventSigmaDefault();
        hands.open(frontmost(said.node, said.event));
      };
      sigma.on("clickNode", picked);
      sigma.on("doubleClickNode", opened);
      sigma.on("clickStage", hands.clear);
      return () => {
        sigma.off("clickNode", picked);
        sigma.off("doubleClickNode", opened);
        sigma.off("clickStage", hands.clear);
      };
    },
    focus: (node) =>
      onceFramed(() => {
        const shown = spin.framed(String(node));
        if (!shown) return;
        void camera.animate(
          { x: shown.x, y: shown.y, ratio: Math.min(camera.ratio, FOCUS_RATIO) },
          { duration: 300 },
        );
      }),
    turn: spin.turn,
    turned: spin.turned,
    kill: () => {
      waiting = null;
      sigma.off("afterRender", drew);
      sigma.off("doubleClickStage", whole);
      camera.off("updated", zoomed);
      sigma.kill();
    },
  };
}
