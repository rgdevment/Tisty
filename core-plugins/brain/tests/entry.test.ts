import { afterEach, describe, expect, it, vi } from "vitest";
import { t } from "../src/locales";

vi.mock("../src/bridge", () => ({
  hello: () => Promise.resolve({ look: { theme: {}, dark: true, language: "en" } }),
  onLook: () => () => {},
  call: (method: string) =>
    Promise.resolve(method === "store.list" ? { items: [], next: null } : null),
  copy: () => Promise.resolve(),
  ask: () => Promise.resolve(),
}));
vi.mock("../src/ui/brainsty/drawing", () => ({ drawNetwork: () => null }));
vi.mock("../src/ui/brainsty/layingOut", () => ({
  layOut: () => () => {},
  readyWorker: () => undefined,
}));

afterEach(() => {
  document.body.replaceChildren();
});

describe("the page Tisty loads", () => {
  it("draws the view into its root, dressed as Tisty looks", async () => {
    Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: false });
    const into = document.createElement("div");
    into.id = "root";
    document.body.append(into);

    await import("../src/index");

    await vi.waitFor(() => expect(into.textContent).toContain(t("brainstyNotYet")));
    expect(document.documentElement.dataset.theme).toBe("dark");
  });
});
