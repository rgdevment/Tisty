import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import type { Look } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const bridge = vi.hoisted(() => ({
  hello: vi.fn(),
  onLook: vi.fn(),
  call: vi.fn(),
  copy: vi.fn(),
  ask: vi.fn(),
}));
vi.mock("../src/bridge", () => bridge);
vi.mock("../src/ui/brainsty/layingOut", () => ({ readyWorker: () => undefined }));
vi.mock("../src/ui/Brainsty", () => ({ TRAVEL: "t", SPIN: "s", AGENTS: "a", default: () => null }));

import { t } from "../src/locales";
import { start } from "../src/main";
import Preview from "../src/ui/brainsty/Preview";
import { card } from "./card";

const look = (dark: boolean) => ({ theme: {}, dark, language: "en" }) as unknown as Look;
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
    bridge.hello.mockResolvedValue({ look: look(false) });
    bridge.onLook.mockImplementation((hear: (look: Look) => void) => {
      heard = hear;
    });
    bridge.call.mockImplementation((method: string) =>
      method === "store.list" ? new Promise((done) => held.push(done)) : Promise.resolve(null),
    );

    const started = start(document.createElement("div"));
    await vi.waitFor(() => expect(held).toHaveLength(1));
    expect(theme()).toBe("light");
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
    bridge.hello.mockResolvedValue({ look: look(false) });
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
  let root: Root;
  afterEach(() => act(async () => root.unmount()));

  // Drawn with the plugin's own React, which in a checkout with its packages installed is not the app's.
  const pressed = async () => {
    bridge.call.mockResolvedValue({ ...card, address: "tisty://task/one" });
    const none = () => undefined;
    const neuron = {
      id: "one",
      kind: "task",
      title: "One",
      group: null,
      state: "open",
      day: null,
    } as const;
    root = createRoot(into);
    await act(async () =>
      root.render(<Preview neuron={neuron} ties={0} tied={[]} onOpen={none} onClose={none} />),
    );
    const button = [...into.querySelectorAll("button")].find(
      (one) => one.textContent === t("copyLink"),
    );
    await act(async () => button?.click());
    expect(bridge.copy).toHaveBeenCalledWith({ task: "one" });
  };

  it("says it was copied once Tisty took it", async () => {
    bridge.copy.mockResolvedValue(undefined);
    await pressed();
    expect(into.textContent).toContain(t("linkCopied"));
  });

  it("does not say so when Tisty refused it", async () => {
    bridge.copy.mockRejectedValue(new Error("refused"));
    await pressed();
    expect(into.textContent).not.toContain(t("linkCopied"));
    expect(into.textContent).toContain(t("copyLink"));
  });
});
