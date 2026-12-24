import { readFileSync } from "node:fs";
import { renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import type { Papers } from "../core";
import { type Hands, hereChoices } from "../docMenus";
import { PLUGINS } from "../featureFlags";
import { drawsMermaid, makesDiagrams } from "../plugins/handed";
import { setOpen } from "../plugins/host";
import { useSlashAsks } from "../ui/slashAsks";
import { above } from "./above";

const side = vi.hoisted(() => ({ own: true }));

vi.mock("../plugins/handed", async (whole) => {
  const real = await whole<typeof import("../plugins/handed")>();
  return {
    ...real,
    tistyDrawsMermaid: () => side.own,
    makesDiagrams: (plugins: readonly OpenPlugin[], own = side.own) =>
      real.makesDiagrams(plugins, own),
  };
});

const drawer = {
  id: "diagrams",
  name: "Diagramas",
  granted: ["ui.blocks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: "mermaid", title: "Diagrama", entry: "b.html", window: "w.html" }],
    create: [
      {
        id: "flow",
        title: "Diagrama nuevo",
        language: "mermaid",
        folder: { title: "Diagramas" },
        starts: [{ id: "blank", title: "Vacío", source: "starts/x.mmd" }],
      },
    ],
  },
} as unknown as OpenPlugin;

const hands = { papers: { folders: [], docs: [] } as unknown as Papers } as unknown as Hands;
const offered = () =>
  hereChoices(hands)
    .map((one) => one.key)
    .filter((key) => key === "newDiagram" || key.startsWith("create:"));

const never = () => {};
const kinds = () =>
  renderHook(() =>
    useSlashAsks({
      bolted: false,
      leafy: true,
      lodged: { agents: false, diary: false, agentFile: false },
      file: "a",
      tags: [],
      linkable: [],
      headsOf: never,
      onError: never,
      onPicked: never,
    } as unknown as Parameters<typeof useSlashAsks>[0]),
  ).result.current?.kinds.filter((kind) => kind.startsWith("diagram"));

afterEach(() => {
  side.own = true;
  setOpen(null);
});

describe("who makes a diagram", () => {
  it("is Tisty while it draws them, with no plugin asked", () => {
    expect(offered()).toEqual(["newDiagram"]);
    expect(kinds()).toEqual(["diagram", "diagramFrom"]);
  });

  it("is only the plugin once the fence is handed over", () => {
    side.own = false;
    setOpen([drawer]);

    expect(offered()).toEqual(["create:diagrams/flow"]);
    expect(kinds()).toEqual(["diagram", "diagramFrom"]);
  });

  it("is nobody once the fence is handed over and the plugin is closed", () => {
    side.own = false;
    setOpen([]);

    expect(offered()).toEqual([]);
    expect(kinds()).toEqual([]);
    expect(makesDiagrams([], false)).toBe(false);
  });

  it("is handed over by the plugins flag alone, to the window as to the core", async () => {
    const real = await vi.importActual<typeof import("../plugins/handed")>("../plugins/handed");
    const core = readFileSync(above("crates/tisty-markdown/src/diagrams.rs"), "utf8");

    expect(real.tistyDrawsMermaid()).toBe(!PLUGINS);
    expect(core).toMatch(
      /pub const fn handed_over\(\) -> bool \{\s+cfg!\(tisty_flag = "plugins"\)/,
    );
  });
});

it("leaves every fence to Tisty with the flag off, and with it on only to a plugin that draws it", () => {
  expect(drawsMermaid(undefined, [])).toBe(!PLUGINS);
  expect(drawsMermaid(undefined, [drawer])).toBe(true);
});
