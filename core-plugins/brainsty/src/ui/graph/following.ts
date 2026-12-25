import { remembered } from "../../core/remembered.ts";
import type { Seeing } from "../../core/seeing.ts";
import type { State } from "../network.ts";
import type { Graph } from "./graph.ts";

/** Tells the graph what the person sees now, and only what is other since it was last told. */
export function following(graph: Graph, seen: Seeing): (now: State) => void {
  const hide = remembered(graph.hide);
  const light = remembered((picked: number | null, alike: ReturnType<Seeing["alike"]>) =>
    graph.light(
      picked,
      alike.map((one) => one.node),
    ),
  );
  const guess = remembered(graph.showGuesses);
  const move = remembered(graph.move);
  return (now) => {
    hide(seen.hidden(now));
    light(now.picked, seen.alike(now));
    guess(now.sift.alike);
    move(now.motions.travel, now.motions.spin);
  };
}
