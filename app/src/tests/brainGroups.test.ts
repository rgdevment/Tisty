import { describe, expect, it } from "vitest";
import { AGENTS_ICON, AGENTS_NAME, folderShown } from "../agentsSync";
import type { List } from "../api/tasks";
import { brainGroups } from "../brainGroups";
import type { Folded } from "../core";
import { AGENTS_HUE } from "../folders";

const folder = (id: string, over: Partial<Folded> = {}): Folded => ({
  id,
  name: id,
  parent: null,
  icon: null,
  color: null,
  holds: 0,
  archived: false,
  away: false,
  ...over,
});

const agentsRoot = folder("root", { name: AGENTS_NAME, icon: AGENTS_ICON, color: "blue" });
const list: List = { id: "l1", name: "Inbox", order: "a", color: "green" };

describe("brainGroups", () => {
  it("paints the Agents folder in its own hue whatever color it was stored with", () => {
    const [one] = brainGroups([agentsRoot], []);
    expect(one.color).toBe(AGENTS_HUE);
    expect(one.name).toBe(folderShown(agentsRoot));
  });

  it("keeps the own color of a folder that is not Agents", () => {
    const [one] = brainGroups([folder("a", { color: "pink" })], []);
    expect(one.color).toBe("pink");
    expect(one.agents).toBe(false);
  });

  it("marks the Agents root and every folder under it, and no other", () => {
    const child = folder("child", { parent: "root" });
    const deep = folder("deep", { parent: "child" });
    const other = folder("other");
    const marked = brainGroups([agentsRoot, child, deep, other], []);
    expect(marked.map((one) => [one.id, "agents" in one && one.agents])).toEqual([
      ["root", true],
      ["child", true],
      ["deep", true],
      ["other", false],
    ]);
  });

  it("says each folder as the window names it", () => {
    const mine = folder("mine", {
      parent: "root",
      name: "pc",
      agents: { computer: "Laptop", mine: false, room: false },
    });
    const [, shown] = brainGroups([agentsRoot, mine], []);
    expect(shown.name).toBe("Laptop");
  });

  it("puts the lists after the folders, with what a plugin is told and no more", () => {
    const all = brainGroups([folder("a")], [list]);
    expect(all).toHaveLength(2);
    expect(all[1]).toEqual({ id: "l1", name: "Inbox", color: "green", agents: false });
  });

  it("gives nothing for no folders and no lists", () => {
    expect(brainGroups([], [])).toEqual([]);
  });
});
