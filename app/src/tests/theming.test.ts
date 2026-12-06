import { beforeEach, describe, expect, it, vi } from "vitest";

const win = vi.hoisted(() => ({ label: "main", rendered: () => {} }));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ label: win.label, onFocusChanged: () => Promise.resolve(() => {}) }),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => new Promise(() => {}) }));

// The theme is painted before anything renders, but the render still lands later, behind a timer. Each load waits for it,
// or it would fire after the environment is torn down and fail with "document is not defined".
vi.mock("react-dom/client", () => ({
  default: { createRoot: () => ({ render: () => win.rendered() }) },
}));
vi.mock("../App", () => ({ default: () => null }));
vi.mock("../Moving", () => ({ default: () => null }));
vi.mock("../Quick", () => ({ default: () => null }));
vi.mock("../Viewing", () => ({ default: () => null }));

describe("every window paints itself in the system theme", () => {
  const dark = (yes: boolean) => {
    window.matchMedia = ((query: string) => ({
      matches: yes,
      media: query,
      onchange: null,
      addEventListener: () => {},
      removeEventListener: () => {},
      addListener: () => {},
      removeListener: () => {},
      dispatchEvent: () => false,
    })) as unknown as typeof window.matchMedia;
  };

  const load = async (label: string, wantsDark: boolean) => {
    win.label = label;
    dark(wantsDark);
    document.documentElement.removeAttribute("data-theme");
    document.body.innerHTML = '<div id="root"></div>';
    vi.resetModules();
    const rendered = new Promise<void>((done) => {
      win.rendered = done;
    });
    await import("../main");
    await rendered;
  };

  beforeEach(() => {
    vi.resetModules();
  });

  it("paints the main window dark where the desktop is dark", async () => {
    await load("main", true);

    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
  });

  it("paints quick capture dark too, which is what it never did", async () => {
    await load("quick", true);

    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
  });

  it("paints quick capture light where the desktop is light", async () => {
    await load("quick", false);

    expect(document.documentElement.getAttribute("data-theme")).toBe("light");
  });
});
