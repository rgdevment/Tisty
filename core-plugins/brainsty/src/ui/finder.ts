import { each, made, place, say } from "../../sdk/draw.ts";
import type { Network } from "../core/network.ts";
import { type Sift, sifting } from "../core/sifting.ts";
import { t } from "../words/index.ts";
import { type Filters, filtersPanel } from "./filters.ts";
import { icon } from "./icon.ts";

export interface Finder {
  readonly query: string;
  readonly hits: readonly number[];
  readonly sift: Sift;
  /** Whether the files of the agents are shown, or null when the network holds none. */
  readonly agentsShown: boolean | null;
}

interface Actions extends Filters {
  ask(query: string): void;
  choose(node: number): void;
}

function hitRow(node: number, choose: Actions["choose"]) {
  const [title, kind] = [made("span", { className: "name" }), made("span", { className: "kind" })];
  const press = made("button", { type: "button", onclick: () => choose(node) }, title, kind);
  const row = made("li", {}, press);
  return (_: number, { nodes }: Network) => {
    say(title, nodes[node].title);
    say(kind, t(`brainstyOne_${nodes[node].kind}`));
    return row;
  };
}

/** The search and the filters, over the network. */
export function finderPanel(network: Network, tags: readonly number[], actions: Actions) {
  let drawn: Finder | null = null;
  let isOpen = false;
  const box = made("input", {
    type: "search",
    oninput: () => actions.ask(box.value),
    onkeydown: (event) => {
      const [first] = drawn?.hits ?? [];
      if (event.key !== "Enter" || first === undefined) return;
      event.preventDefault();
      actions.choose(first);
    },
  });
  const turn = made(
    "button",
    {
      type: "button",
      onclick: () => {
        isOpen = !isOpen;
        if (drawn) draw(drawn);
      },
    },
    icon("filter", ""),
  );
  const search = made("div", { className: "search floating" }, icon("search", ""), box, turn);
  const nothing = made("li", { className: "nothing" });
  const list = made("ul", { className: "hits floating" });
  const element = made("div", { className: "finder" });
  const drawHits = each(String, (node: number) => hitRow(node, actions.choose));
  const drawFilters = filtersPanel(network, tags, actions);

  function draw(now: Finder): HTMLElement {
    drawn = now;
    const { query, hits, sift, agentsShown } = now;
    if (box.value !== query) box.value = query;
    box.placeholder = t("brainstySearch");
    box.ariaLabel = t("brainstySearch");
    turn.ariaLabel = t("brainstyFilters");
    turn.title = t("brainstyFilters");
    turn.ariaExpanded = String(isOpen);
    turn.classList.toggle("on", sifting(sift));
    say(nothing, t("brainstyNothingFound"));
    place(list, hits.length > 0 ? drawHits(hits, network) : [nothing]);
    place(element, [
      search,
      query.trim() ? list : null,
      isOpen ? drawFilters(sift, agentsShown) : null,
    ]);
    return element;
  }
  return {
    draw,
    focus: () => box.focus(),
    holdsFocus: () => document.activeElement === box,
  };
}
