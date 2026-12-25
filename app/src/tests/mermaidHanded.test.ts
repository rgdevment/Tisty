import { renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import type { Papers } from "../core";
import { type Hands, hereChoices } from "../docMenus";
import { makesDiagrams } from "../plugins/handed";
import { setOpen } from "../plugins/host";
import { type Official, tellWent } from "../plugins/went";
import { useSlashAsks } from "../ui/slashAsks";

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
    .filter((key) => key.startsWith("create:"));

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
  setOpen(null);
  tellWent([]);
});

describe("who makes a diagram", () => {
  it("is the plugin, in the menus and in the slash alike", () => {
    setOpen([drawer]);

    expect(offered()).toEqual(["create:diagrams/flow"]);
    expect(kinds()).toEqual(["diagram", "diagramFrom"]);
  });

  it("is still asked for while the plugin is wanted and shut", () => {
    setOpen([]);

    expect(offered()).toEqual([]);
    expect(kinds()).toEqual(["diagram", "diagramFrom"]);
    expect(makesDiagrams([])).toBe(false);
  });

  it.each<[string, Official[]]>([
    ["wanted", []],
    ["turned off", ["diagrams"]],
  ])("is another plugin that brings one, with Tisty's own %s", (_, went: Official[]) => {
    const other = { ...drawer, id: "mermaid" };
    setOpen([other]);
    tellWent(went);

    expect(makesDiagrams([other])).toBe(true);
    expect(offered()).toEqual(["create:mermaid/flow"]);
    expect(kinds()).toEqual(["diagram", "diagramFrom"]);
  });

  it("is nobody once the person turned the plugin off", () => {
    setOpen([]);
    tellWent(["diagrams"]);

    expect(offered()).toEqual([]);
    expect(kinds()).toEqual([]);
    expect(makesDiagrams([])).toBe(false);
  });
});
