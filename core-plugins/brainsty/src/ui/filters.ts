import { made, place, say } from "../../sdk/draw.ts";
import type { Network } from "../core/network.ts";
import { EVERYTHING, KINDS, PERIODS, type Sift, STANDINGS, sifting } from "../core/sifting.ts";
import { t } from "../words/index.ts";

export interface Filters {
  sift(next: Sift): void;
  showAgents(shown: boolean): void;
}

const toggled = <T>(all: ReadonlySet<T>, one: T): ReadonlySet<T> => {
  const next = new Set(all);
  if (!next.delete(one)) next.add(one);
  return next;
};

function chip(press: () => void) {
  const one = made("button", { type: "button", className: "chip", onclick: press });
  return (words: string, isOn: boolean, what = ""): HTMLElement => {
    say(one, words);
    one.ariaPressed = String(isOn);
    if (one.title !== what) one.title = what;
    return one;
  };
}

function row() {
  const name = made("span", { className: "name" });
  const one = made("div", { className: "row" });
  return (words: string | null, chips: readonly (HTMLElement | null)[]): HTMLElement => {
    say(name, words ?? "");
    place(one, [words === null ? null : name, ...chips]);
    return one;
  };
}

/** What of the network is shown: by kind, by state, by when it was touched and by tag. */
export function filtersPanel(network: Network, tags: readonly number[], actions: Filters) {
  let now = EVERYTHING;
  let agents = false;
  const change = (next: Partial<Sift>) => actions.sift({ ...now, ...next });

  const kinds = KINDS.map((kind) => chip(() => change({ kinds: toggled(now.kinds, kind) })));
  const alike = chip(() => change({ alike: !now.alike }));
  const theirs = chip(() => actions.showAgents(!agents));
  const standings = STANDINGS.map((one) =>
    chip(() => change({ standings: toggled(now.standings, one) })),
  );
  const periods = PERIODS.map((days) => chip(() => change({ days })));
  const [byKind, byState, byPeriod] = [row(), row(), row()];

  const any = made("option", { value: "" });
  const tag = made(
    "select",
    { onchange: () => change({ tag: tag.value === "" ? null : Number(tag.value) }) },
    any,
    ...tags.map((node) => made("option", { value: String(node) }, `#${network.nodes[node].title}`)),
  );
  const tagName = made("span");
  const byTag = made("label", {}, tagName, tag);
  const legend = made("legend", { className: "unseen" });
  const all = made("button", {
    type: "button",
    className: "all",
    onclick: () => actions.sift(EVERYTHING),
  });
  const element = made("fieldset", { className: "filters floating" });

  return (sift: Sift, agentsShown: boolean | null): HTMLElement => {
    now = sift;
    agents = agentsShown === true;
    say(legend, t("brainstyFilters"));
    say(tagName, t("brainstyTag"));
    say(any, t("brainstyAnyTag"));
    say(all, t("brainstyEverything"));
    const chosen = sift.tag === null ? "" : String(sift.tag);
    if (tag.value !== chosen) tag.value = chosen;
    place(element, [
      legend,
      byKind(t("brainstyShowing"), [
        ...KINDS.map((kind, at) => kinds[at](t(`brainstyKind_${kind}`), sift.kinds.has(kind))),
        alike(t("brainstyAlike"), sift.alike, t("brainstyAlikeWhat")),
        agentsShown === null
          ? null
          : theirs(t("brainstyShowAgents"), agentsShown, t("brainstyLegendAgentsWhat")),
      ]),
      byState(
        null,
        STANDINGS.map((one, at) =>
          standings[at](t(`brainstyStanding_${one}`), sift.standings.has(one)),
        ),
      ),
      byPeriod(
        t("brainstyPeriod"),
        PERIODS.map((days, at) => periods[at](t(`brainstyPeriod_${days}`), sift.days === days)),
      ),
      byTag,
      sifting(sift) ? all : null,
    ]);
    return element;
  };
}
