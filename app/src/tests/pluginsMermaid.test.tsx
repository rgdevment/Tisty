import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import { PLUGINS } from "../featureFlags";
import { adopt, fill, t } from "../locales";
import { setOpen } from "../plugins/host";
import { refusedAs } from "../plugins/keeping";
import Plugins from "../ui/Plugins";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  open: [] as unknown,
}));

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  COMMUNITY_PLUGINS: true,
}));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    if (cmd === "plugins_listed")
      return Promise.resolve({ community: true, safe: null, plugins: [] });
    if (cmd === "plugin_places") return Promise.resolve({ lists: [], folders: [] });
    if (cmd === "plugins_away") return Promise.resolve([]);
    if (cmd === "plugins_open") return Promise.resolve(ipc.open);
    return Promise.resolve(null);
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: () => Promise.resolve(null),
  ask: () => Promise.resolve(true),
}));

const called = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const block = (language: string) => ({ language, title: language, entry: "b.html" });

const drawing = (
  id: string,
  over: Partial<OpenPlugin> = {},
  languages: string[] = [],
): OpenPlugin => ({
  id,
  name: `Name ${id}`,
  granted: ["ui.blocks"],
  drawsMermaid: true,
  contributes: { commands: [], views: [], bars: [], blocks: languages.map(block) },
  ...over,
});

const picker = () => screen.queryByRole("combobox", { name: t("pluginMermaid") });

const mount = async (open: OpenPlugin[]) => {
  setOpen(open);
  ipc.open = open;
  render(<Plugins tell={vi.fn()} fail={vi.fn()} />);
  await screen.findByRole("switch", { name: t("pluginsCommunity") });
  await waitFor(() => expect(called("plugins_listed").length).toBeGreaterThan(0));
};

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  ipc.open = [];
});

afterEach(() => {
  setOpen(null);
  adopt("en");
});

describe("the mermaid picker in Settings > Plugins", () => {
  it("is not shown when no plugin may draw the diagrams", async () => {
    await mount([drawing("acme-a", { drawsMermaid: false })]);

    expect(picker()).toBeNull();
  });

  it("is not shown while only Tisty's own plugin may draw them", async () => {
    await mount([drawing("diagrams", {}, ["mermaid", "mmd"])]);

    expect(picker()).toBeNull();
  });

  it("offers Tisty and the one drawing, so the person can go back", async () => {
    await mount([drawing("acme-a", {}, ["mermaid", "mmd"])]);

    const box = picker() as HTMLSelectElement;
    expect(box.value).toBe("acme-a");
    await userEvent.selectOptions(box, "");

    await waitFor(() => expect(called("plugin_draws_mermaid")).toHaveLength(1));
    expect(called("plugin_draws_mermaid")[0].args).toEqual({ id: null });
  });

  it("offers Tisty's own plugin in the place of Tisty while it is open", async () => {
    await mount([drawing("diagrams", {}, ["mermaid"]), drawing("acme-a")]);

    const box = picker() as HTMLSelectElement;
    expect(box.value).toBe("diagrams");
    expect(Array.from(box.options).map((one) => one.value)).toEqual(["diagrams", "acme-a"]);
  });

  it("is shown when two plugins may draw them, naming each and the one drawing", async () => {
    await mount([drawing("acme-a", {}, ["mermaid"]), drawing("acme-b")]);

    const box = picker() as HTMLSelectElement;
    expect(box.value).toBe("acme-a");
    expect(Array.from(box.options).map((one) => one.textContent)).toEqual([
      t("pluginMermaidOwn"),
      "Name acme-a",
      "Name acme-b",
    ]);
    expect(screen.getByText(t("pluginMermaidWhy"))).toBeTruthy();
  });

  it("stays with Tisty when one may and the person has not chosen it", async () => {
    await mount([drawing("acme-a")]);

    const box = picker() as HTMLSelectElement;
    expect(box.value).toBe("");
    expect(Array.from(box.options).map((one) => one.textContent)).toEqual([
      t("pluginMermaidOwn"),
      "Name acme-a",
    ]);
  });

  it("is shown for two that may draw it while none carries the block", async () => {
    await mount([drawing("acme-a"), drawing("acme-b")]);

    expect((picker() as HTMLSelectElement).value).toBe("");
  });

  it("picking one asks for it and then opens the plugins again", async () => {
    await mount([drawing("acme-a", {}, ["mermaid"]), drawing("acme-b")]);

    await userEvent.selectOptions(picker() as HTMLSelectElement, "acme-b");

    await waitFor(() => expect(called("plugin_draws_mermaid")).toHaveLength(1));
    expect(called("plugin_draws_mermaid")[0].args).toEqual({ id: "acme-b" });
    await waitFor(() => expect(called("plugins_open")).toHaveLength(PLUGINS ? 1 : 0));
    const order = ipc.calls.map((one) => one.cmd);
    if (PLUGINS) {
      expect(order.indexOf("plugin_draws_mermaid")).toBeLessThan(order.indexOf("plugins_open"));
    }
  });

  it("follows the plugins opened again: once the pick carries the block it stays shown with that one", async () => {
    await mount([drawing("acme-a"), drawing("acme-b")]);
    ipc.open = [drawing("acme-a"), drawing("acme-b", {}, ["mermaid", "mmd"])];

    await userEvent.selectOptions(picker() as HTMLSelectElement, "acme-b");

    if (PLUGINS) await waitFor(() => expect((picker() as HTMLSelectElement).value).toBe("acme-b"));
  });
});

describe("the refusal of a plugin that wants Tisty's mermaid and does not draw its blocks", () => {
  it("names the library and says it can bring its own, in each language", () => {
    for (const tongue of ["en", "es", "fr"] as const) {
      adopt(tongue);
      expect(refusedAs("libraryLent", "mermaid@12")).toBe(
        fill("pluginNoLibraryLent", "mermaid@12"),
      );
      expect(refusedAs("libraryLent", "mermaid@12")).toContain("mermaid@12");
    }
  });
});

describe("the refusal of a plugin that wants the mermaid fence unreviewed", () => {
  it("says only a plugin Tisty reviewed may draw those blocks, in each language", () => {
    expect(refusedAs("reviewedFence", "mermaid")).toBe(fill("pluginNoReviewedFence", "mermaid"));
    expect(refusedAs("reviewedFence", "mermaid")).toBe(
      "It wants to draw the mermaid blocks, and only a plugin Tisty reviewed may. It does not install.",
    );
    adopt("es");
    expect(refusedAs("reviewedFence", "mermaid")).toContain("mermaid");
    expect(refusedAs("reviewedFence", "mermaid")).not.toContain("pluginNo");
    adopt("fr");
    expect(refusedAs("reviewedFence", "mermaid")).toContain("mermaid");
    expect(refusedAs("reviewedFence", "mermaid")).not.toContain("pluginNo");
  });
});
