import { expect, it, vi } from "vitest";

const drawn = vi.hoisted(() => ({ shows: (_: string): boolean => false }));
vi.mock("../src/ui/graph/graph.ts", () => ({
  graphOn: (_: unknown, __: unknown, how: { pictures: typeof drawn }) => {
    drawn.shows = how.pictures.shows;
    const idle = () => undefined;
    return { hide: idle, light: idle, showGuesses: idle, move: idle, focus: idle, stop: idle };
  },
}));
vi.mock("../sdk/bridge.ts", () => ({ call: vi.fn() }));

import type { Hands } from "../src/ui/hands.ts";
import { networkPanel } from "../src/ui/network.ts";

it("leaves a file that got no picture to the icon of its kind", () => {
  const network = { nodes: [], edges: [], near: null, leftOut: null, guessed: [], groups: [] };
  const hands = { kept: () => undefined, lacksPicture: (id: string) => id === "torn.svg" };

  networkPanel(document.body, network, hands as unknown as Hands);

  expect(["torn.svg", "map.svg", "a.pdf"].filter(drawn.shows)).toEqual(["map.svg"]);
});
