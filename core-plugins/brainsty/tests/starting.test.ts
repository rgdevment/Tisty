import type { Look } from "tisty-api";
import { beforeEach, describe, expect, it, vi } from "vitest";

const bridge = vi.hoisted(() => ({ hello: vi.fn(), onAsked: vi.fn(), call: vi.fn() }));
vi.mock("../sdk/bridge.ts", () => ({
  get hello() {
    return bridge.hello();
  },
  onAsked: bridge.onAsked,
  call: bridge.call,
  saidOf: () => undefined,
  Refused: class extends Error {},
}));
vi.mock("../src/core/laying-out.ts", () => ({ readyWorker: () => undefined }));
vi.mock("../src/ui/network.ts", () => ({ OPENED: "o" }));

import { wear } from "../sdk/look.ts";
import { cardOf } from "../src/api/network.ts";
import { copyLink } from "../src/api/places.ts";
import { cardPanel } from "../src/ui/card.ts";
import type { Hands } from "../src/ui/hands.ts";
import { start } from "../src/view.ts";
import { t } from "../src/words/index.ts";
import { act } from "./act.ts";
import { card } from "./card.ts";

const look = (dark: boolean) => ({ theme: {}, hues: {}, dark, language: "en" }) as unknown as Look;
// As the bridge does: the page wears the look before it hears of it.
const greeted = async (look: Look) => {
  wear(look);
  return { look };
};
const theme = () => document.documentElement.dataset.theme;
const networkAsked = () =>
  act(() => vi.waitFor(() => expect(bridge.call).toHaveBeenCalledWith("links.getNetwork", {})));

beforeEach(() => {
  for (const one of Object.values(bridge)) one.mockReset();
});

describe("the view as it starts", () => {
  it("wears a look that comes while it still reads what the person left", async () => {
    let heard: ((look: Look) => void) | undefined;
    const held: ((there: { items: string[]; next: null }) => void)[] = [];
    bridge.hello.mockImplementation(() => greeted(look(false)));
    bridge.onAsked.mockImplementation((method: string, hear: (look: Look) => void) => {
      if (method === "look.changed") heard = hear;
    });
    bridge.call.mockImplementation((method: string) =>
      method === "store.list" ? new Promise((done) => held.push(done)) : Promise.resolve(null),
    );

    const started = start(document.createElement("div"));
    await vi.waitFor(() => expect(held).toHaveLength(1));
    expect(theme()).toBe("light");
    wear(look(true));
    heard?.(look(true));
    await act(async () => {
      for (const done of held) done({ items: [], next: null });
      await started;
    });
    await networkAsked();

    expect(theme()).toBe("dark");
  });
});

describe("the browser's own menu", () => {
  it("stays out of the view, except where the person writes", async () => {
    bridge.hello.mockImplementation(() => greeted(look(false)));
    bridge.call.mockImplementation(async (method: string) =>
      method === "store.list" ? { items: [], next: null } : null,
    );
    const into = document.createElement("div");
    document.body.append(into);
    await act(() => start(into));
    await networkAsked();
    const field = document.createElement("input");
    document.body.append(field);
    const opens = (on: Element) =>
      on.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }));

    expect(opens(into)).toBe(false);
    expect(opens(field)).toBe(true);
  });
});

describe("copying a link from the card", () => {
  const into = document.createElement("div");
  let copying: () => Promise<null>;

  const pressed = async () => {
    bridge.call.mockImplementation(async (method: string) =>
      method === "ui.copy" ? copying() : { ...card, address: "tisty://task/one" },
    );
    const none = () => undefined;
    const neuron = {
      id: "one",
      kind: "task",
      title: "One",
      group: null,
      state: "open",
      day: null,
    } as const;
    const panel = cardPanel({ cardOf, copyLink, why: () => "no" } as unknown as Hands, {
      pick: none,
      close: none,
    });
    const picked = { neuron, ties: 0, tied: [], zone: undefined, alike: [], users: [] };
    into.replaceChildren(panel.draw({ ...picked, nodeOf: none }));
    await act(none);
    const button = [...into.querySelectorAll("button")].find(
      (one) => one.textContent === t("copyLink"),
    );
    await act(async () => button?.click());
    expect(bridge.call).toHaveBeenCalledWith("ui.copy", { task: "one" });
  };

  it("says it was copied once Tisty took it", async () => {
    copying = async () => null;
    await pressed();
    expect(into.textContent).toContain(t("linkCopied"));
  });

  it("says why instead when Tisty refused it", async () => {
    copying = () => Promise.reject(new Error("refused"));
    await pressed();
    expect(into.textContent).not.toContain(t("linkCopied"));
    expect(into.textContent).toContain(t("copyLink"));
    expect(into.querySelector('[role="alert"]')?.textContent).toBe("no");
  });

  it("stops saying it was copied when copying it again fails", async () => {
    copying = async () => null;
    await pressed();
    copying = () => Promise.reject(new Error("refused"));
    const again = [...into.querySelectorAll("button")].find(
      (one) => one.textContent === t("linkCopied"),
    );
    await act(async () => again?.click());
    expect(into.textContent).not.toContain(t("linkCopied"));
    expect(into.querySelector('[role="alert"]')?.textContent).toBe("no");
  });
});
