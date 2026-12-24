import { made, place, say } from "../../sdk/draw.ts";
import type { Named, Network } from "../core/network.ts";
import { counted, NODES, TIES } from "../words/format.ts";
import { fill, t } from "../words/index.ts";
import type { Hands } from "./hands.ts";
import { icon } from "./icon.ts";
import { type NetworkPanel, networkPanel } from "./network.ts";
import { waiting } from "./waiting.ts";

/** What was read: a network, none while Tisty still builds it, or why it could not be. */
export type Read = { readonly network: Network | null } | { readonly failed: string };

export interface View {
  /** Says it is reading, as it does from the start. */
  wait(): void;
  show(read: Read): void;
  /** Draws again what depends on how Tisty looks and speaks. */
  redraw(): void;
  /** Takes the names and colours the folders and lists have now. */
  regroup(now: readonly Named[]): void;
  close(): void;
}

// Escape typed into a field elsewhere in the window belongs there.
const meantFor = (view: Element, target: EventTarget | null): boolean =>
  !(target instanceof Element) ||
  target.closest("input, textarea, select, [contenteditable]") === null ||
  view.contains(target);

function counting() {
  const [all, out] = [made("span"), made("span")];
  const one = made("p", { className: "counted" });
  return (network: Network): HTMLElement => {
    const { nodes, edges, leftOut } = network;
    say(all, fill("brainstyCounted", counted(nodes.length, NODES), counted(edges.length, TIES)));
    if (leftOut) {
      say(
        out,
        fill("brainstyLeftOut", counted(leftOut.nodes, NODES), counted(leftOut.edges, TIES)),
      );
    }
    place(one, [all, leftOut ? out : null]);
    return one;
  };
}

// The panel can change width while the window keeps its own, and sigma draws again only when the window is resized.
function watchingWidth(view: Element): () => void {
  let frame = 0;
  const watching = new ResizeObserver(() => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => window.dispatchEvent(new Event("resize")));
  });
  watching.observe(view);
  return () => {
    cancelAnimationFrame(frame);
    watching.disconnect();
  };
}

/** The whole view: its header, and under it the wait, the network, or why there is none. */
export function brainstyView(into: Element, hands: Hands, retry: () => void): View {
  const name = made("span");
  const title = made("h1", {}, icon("network", "of-title"), name);
  const header = made("header", {}, title);
  const inside = made("div", { className: "inside" });
  const view = made("section", { className: "brainsty" }, header, inside);
  const [drawCount, drawWait] = [counting(), waiting()];
  const why = made("p", { role: "alert" });
  const again = made("button", { type: "button", onclick: retry });
  const trouble = made("div", { className: "said trouble" }, why, again);
  let read: Read | null = null;
  let panel: NetworkPanel | null = null;

  const insteadOf = (said: Read): HTMLElement => {
    if ("failed" in said) {
      say(again, t("brainstyRetry"));
      return trouble;
    }
    const word = said.network === null ? "brainstyNotYet" : "brainstyEmpty";
    return made("p", { className: "said", role: "status" }, t(word));
  };
  const draw = () => {
    const network = read && "network" in read ? read.network : null;
    view.ariaLabel = t("brainsty");
    say(name, t("brainsty"));
    place(header, [title, network && drawCount(network)]);
    if (panel) return panel.redraw();
    place(inside, [read ? insteadOf(read) : drawWait()]);
  };
  // Heard after the rest of the window, so a menu or a dialog open over the view shuts first.
  const leave = (event: KeyboardEvent) => {
    if (event.key !== "Escape" || event.defaultPrevented || !meantFor(view, event.target)) return;
    event.preventDefault();
    if (!panel?.letGo()) hands.leave();
  };

  into.append(view);
  draw();
  window.addEventListener("keydown", leave);
  const unwatch = watchingWidth(view);

  return {
    wait() {
      read = null;
      draw();
    },
    show(next) {
      const network = "network" in next ? next.network : null;
      // Written again even when it says the same, so a screen reader tells each reading that failed.
      if ("failed" in next) why.replaceChildren(next.failed);
      if (!network?.nodes.length) {
        read = next;
        return draw();
      }
      // The wait stays on screen until the network is drawn over it.
      place(header, [title, drawCount(network)]);
      panel = networkPanel(inside, network, hands);
      read = next;
      place(inside, [panel.element]);
      panel.focus();
    },
    redraw: draw,
    regroup: (now) => panel?.regroup(now),
    close() {
      window.removeEventListener("keydown", leave);
      unwatch();
      panel?.close();
      view.remove();
    },
  };
}
