import { beforeEach, describe, expect, it, vi } from "vitest";

const store = vi.hoisted(() => ({
  folders: [] as (string | undefined)[],
  wrote: [] as { id: string; body: string }[],
  added: [] as string[],
  looks: [] as (string | undefined)[][],
  shelves: [] as unknown[],
  listed: 0,
  making: [] as unknown[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: { folder?: string; making?: string }) => {
    if (cmd !== "doc_new") return Promise.resolve(null);
    store.folders.push(args.folder);
    store.making.push(args.making);
    return Promise.resolve({ id: `mac0-000${store.folders.length}`, title: "" });
  },
}));

vi.mock("../core", () => ({
  docNew: (folder?: string) => {
    store.folders.push(folder);
    return Promise.resolve({ id: `mac0-000${store.folders.length}`, title: "" });
  },
  docWrite: (id: string, body: string) => {
    store.wrote.push({ id, body });
    return Promise.resolve({ id, title: "" });
  },
  docs: () => {
    store.listed += 1;
    return Promise.resolve({ folders: store.shelves, docs: [] });
  },
  folderAdd: (name: string, _parent?: string, icon?: string, color?: string) => {
    store.added.push(name);
    store.looks.push([icon, color]);
    return Promise.resolve("01NEW");
  },
}));

import { readFileSync } from "node:fs";
import { spawned } from "../making";
import { OFFICIAL_ICONS } from "../officialIcons";
import { above } from "./above";

beforeEach(() => {
  store.folders = [];
  store.wrote = [];
  store.added = [];
  store.looks = [];
  store.shelves = [];
  store.listed = 0;
  store.making = [];
});

describe("making a document that another one will point at", () => {
  it("puts it in the folder it was asked to, so it lands beside its parent", async () => {
    await spawned("Anexo del contrato", "01H");

    expect(store.folders).toEqual(["01H"]);
  });

  it("leaves it unfiled when there is no folder to inherit", async () => {
    await spawned("Suelto");

    expect(store.folders).toEqual([undefined]);
  });

  it("writes the name as the title, so it is not born untitled", async () => {
    await spawned("Minuta del lunes", "01H");

    expect(store.wrote[0].body).toBe("# Minuta del lunes\n\n");
  });

  it("gives back a card already written, ready to insert", async () => {
    const born = await spawned("Minuta", "01H");

    expect(born.said).toBe("![Minuta](tisty:doc/mac0-0001)");
    expect(born.id).toBe("mac0-0001");
  });

  it("makes nothing at all when the name is only spaces", async () => {
    await expect(spawned("   ", "01H")).rejects.toThrow();

    expect(store.folders).toEqual([]);
    expect(store.wrote).toEqual([]);
  });
});

describe("the diagrams' folder as the core knows it", () => {
  const core = readFileSync(above("crates/tisty-core/src/dressing.rs"), "utf8");
  const constant = (name: string) => core.match(new RegExp(`${name}: &str = "([^"]+)"`))?.[1];
  const home = JSON.parse(readFileSync(above("core-plugins/diagrams/manifest.json"), "utf8"))
    .contributes.create[0].folder;

  it("wears the look the core dresses it in", () => {
    expect(home).toMatchObject({ icon: constant("DIAGRAMS_ICON"), hue: constant("DIAGRAMS_HUE") });
    expect(OFFICIAL_ICONS.diagrams).toBe(home.icon);
  });
});
