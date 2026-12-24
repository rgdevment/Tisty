import type { Look } from "tisty-api";
import { afterEach, describe, expect, it, vi } from "vitest";
import { t } from "../src/words/index.ts";

vi.mock("../sdk/bridge.ts", async () => {
  const { wear } = await import("../sdk/look.ts");
  const look = { theme: {}, hues: {}, dark: true, language: "en" } as unknown as Look;
  return {
    // The page wears the look before it hears of it.
    get hello() {
      wear(look);
      return Promise.resolve({ look });
    },
    onAsked: () => undefined,
    call: (method: string) =>
      Promise.resolve(method === "store.list" ? { items: [], next: null } : null),
    saidOf: () => undefined,
  };
});
vi.mock("../src/ui/graph/drawing.ts", () => ({ drawNetwork: () => null }));
vi.mock("../src/core/laying-out.ts", () => ({
  layOut: () => () => {},
  readyWorker: () => undefined,
}));

afterEach(() => {
  document.body.replaceChildren();
});

describe("the page Tisty loads", () => {
  it("draws the view into its root, dressed as Tisty looks", async () => {
    const into = document.createElement("div");
    into.id = "root";
    document.body.append(into);

    await import("../src/view.ts");

    await vi.waitFor(() => expect(into.textContent).toContain(t("brainstyNotYet")));
    expect(document.documentElement.dataset.theme).toBe("dark");
  });
});
