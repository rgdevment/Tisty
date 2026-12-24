import { drawn, made, place, say } from "../../sdk/draw.ts";
import type { Group, Network } from "../core/network.ts";
import { remembered } from "../core/remembered.ts";
import { counted, NODES, TIES } from "../words/format.ts";
import { fill, t } from "../words/index.ts";
import type { Motions } from "./graph/living.ts";
import { type Palette, paletteNow, type Shape } from "./graph/looks.ts";
import type { Hands } from "./hands.ts";
import { icon } from "./icon.ts";
import { type Legend, type LineKey, legendOf } from "./legend-keys.ts";

const FEW = 6;

export interface Key {
  readonly network: Network;
  readonly groups: readonly Group[];
  readonly motions: Motions;
}

function dot(shape: Shape, size: number, color: string): HTMLElement {
  const one = made("span", { className: `dot ${shape}` });
  one.dataset.shape = shape;
  const across = `${Math.min(14, Math.max(5, size * 1.6))}px`;
  Object.assign(one.style, { width: across, height: across, background: color });
  return one;
}

const picture = (piece: SVGElement): SVGSVGElement =>
  drawn("svg", { viewBox: "0 0 24 8", "aria-hidden": "true", class: "line" }, piece);

const lineOf = ({ color, size, dashed }: LineKey): SVGSVGElement =>
  picture(
    drawn("line", {
      x1: "1",
      y1: "4",
      x2: "23",
      y2: "4",
      stroke: color,
      "stroke-width": String(Math.max(1, size * 1.5)),
      ...(dashed && { "stroke-dasharray": "3 2" }),
    }),
  );

const curveOf = ({ color, size }: { color: string; size: number }): SVGSVGElement =>
  picture(
    drawn("path", {
      d: "M1 7 Q12 -2 23 7",
      fill: "none",
      stroke: color,
      "stroke-width": String(size),
    }),
  );

// The pointer reads what a row means on hovering it; a screen reader hears it as part of the row.
const row = (mark: Element, name: string, what?: string): HTMLElement =>
  made(
    "p",
    { className: "key", title: what },
    made("span", { className: "mark" }, mark),
    made("span", { className: "name" }, name),
    ...(what ? [made("span", { className: "unseen" }, what)] : []),
  );

const part = (title: string, rows: readonly Element[]): HTMLElement =>
  made("div", { className: "part" }, made("h3", {}, title), ...rows);

function toggle(turn: () => void) {
  const name = made("span");
  const light = made("span", { className: "light", ariaHidden: "true" });
  const one = made("button", { type: "button", role: "switch", onclick: turn }, light, name);
  return (words: string, isOn: boolean): HTMLElement => {
    say(name, words);
    one.ariaChecked = String(isOn);
    return one;
  };
}

function coloursPart(more: HTMLElement, { groups, outside }: Legend, all: boolean): HTMLElement {
  const shown = all ? groups : groups.slice(0, FEW);
  return part(t("brainstyLegendColours"), [
    ...shown.map((one) => row(dot("circle", 5, one.color), one.name)),
    ...(groups.length > FEW ? [more] : []),
    ...(outside
      ? [
          row(
            dot("square", 4, outside.color),
            t("brainstyLegendAgents"),
            t("brainstyLegendAgentsWhat"),
          ),
        ]
      : []),
    made("p", { className: "plain-tone" }, t("brainstyLegendPlain")),
  ]);
}

function linesPart({ lines, alike }: Legend): HTMLElement {
  return part(t("brainstyLegendLines"), [
    ...lines.map((one) => row(lineOf(one), t(`brainstyTie_${one.tie}`))),
    ...(alike ? [row(curveOf(alike), t("brainstyAlike"), t("brainstyAlikeWhat"))] : []),
  ]);
}

// The header says how many, and nothing in it can be hovered: Tisty's strip to drag the window lies over it.
const leftOutPart = (leftOut: NonNullable<Network["leftOut"]>): HTMLElement =>
  part(fill("brainstyLeftOut", counted(leftOut.nodes, NODES), counted(leftOut.edges, TIES)), [
    made("p", { className: "left-out" }, t("brainstyLeftOutWhy")),
  ]);

const partsOf = (
  legend: Legend,
  leftOut: Network["leftOut"],
  more: HTMLElement,
  all: boolean,
): HTMLElement[] => [
  ...(leftOut ? [leftOutPart(leftOut)] : []),
  part(
    t("brainstyLegendKinds"),
    legend.kinds.map((one) =>
      row(dot(one.shape, one.size, one.color), t(`brainstyOne_${one.kind}`)),
    ),
  ),
  ...(legend.groups.length > 0 || legend.outside ? [coloursPart(more, legend, all)] : []),
  part(
    t("brainstyLegendStandings"),
    legend.standings.map((one) =>
      row(dot("circle", one.size, one.color), t(`brainstyStanding_${one.standing}`)),
    ),
  ),
  ...(legend.lines.length > 0 || legend.alike ? [linesPart(legend)] : []),
];

/** What each shape, colour and line of the network means, folded until the person opens it. */
export function legendPanel(hands: Pick<Hands, "kept" | "keep">, turn: (motions: Motions) => void) {
  let drawnAs: Key | null = null;
  let isOpen = hands.kept("legend");
  let all = false;
  let was = "";
  let parts: readonly HTMLElement[] = [];

  const redraw = () => drawnAs && draw(drawnAs);
  const moved = (which: keyof Motions) => () => {
    const motions = drawnAs?.motions;
    if (motions) turn({ ...motions, [which]: !motions[which] });
  };
  const name = made("span");
  const head = made(
    "button",
    {
      type: "button",
      className: "head",
      onclick: () => {
        isOpen = !isOpen;
        hands.keep("legend", isOpen);
        redraw();
      },
    },
    icon("chevron"),
    name,
  );
  const more = made("button", {
    type: "button",
    className: "more",
    onclick: () => {
      all = !all;
      redraw();
    },
  });
  const [travel, spin] = [toggle(moved("travel")), toggle(moved("spin"))];
  const motion = made("div", { className: "motion" });
  const inside = made("div", { className: "scroller" });
  const element = made("section", { className: "legend floating" });

  // Its rows are only read, so they are made again when what they say is other, and stay still meanwhile.
  const legendIn = remembered((network: Network, groups: readonly Group[], colours: string) =>
    legendOf(network, groups, JSON.parse(colours) as Palette),
  );
  const partsNow = ({ network, groups }: Key): readonly HTMLElement[] => {
    const legend = legendIn(network, groups, JSON.stringify(paletteNow()));
    const rest = legend.groups.length - FEW;
    say(more, all ? t("brainstyLegendFewer") : fill("brainstyLegendMore", String(rest)));
    const now = JSON.stringify([legend, all, t("brainstyLegend"), t("brainstyLegendColours")]);
    if (now !== was) parts = partsOf(legend, network.leftOut, more, all);
    was = now;
    return parts;
  };

  function draw(key: Key): HTMLElement {
    drawnAs = key;
    const { motions } = key;
    element.ariaLabel = t("brainstyLegend");
    element.classList.toggle("open", isOpen);
    say(name, t("brainstyLegend"));
    head.ariaExpanded = String(isOpen);
    if (isOpen) {
      place(motion, [
        travel(t("brainstyTravellers"), motions.travel),
        spin(t("brainstyTurning"), motions.spin),
      ]);
      place(inside, [motion, ...partsNow(key)]);
    }
    place(element, [head, isOpen ? inside : null]);
    return element;
  }
  return draw;
}
