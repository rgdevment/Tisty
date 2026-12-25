import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/documents", () => ({ docAddress: vi.fn() }));

import { docAddress } from "../api/documents";
import { seen, setGroups, withAddress, withGroups, withNames } from "../plugins/linksSeen";

const address = vi.mocked(docAddress);

beforeEach(() => {
  address.mockReset();
});
afterEach(() => setGroups(null));

describe("withGroups", () => {
  it("names only the groups some node stands in", () => {
    setGroups(() => [
      { id: "f1", name: "Work", color: null, agents: false },
      { id: "f2", name: "Home", color: null, agents: false },
    ]);
    const said = withGroups({ nodes: [{ id: "n", group: "f1" }], edges: [] });
    expect(said).toEqual({
      nodes: [{ id: "n", group: "f1" }],
      edges: [],
      groups: [{ id: "f1", name: "Work", color: null, agents: false }],
    });
  });

  it("says null for a group with no colour", () => {
    setGroups(() => [
      { id: "a", name: "A", color: "coral", agents: true },
      { id: "b", name: "B", color: null, agents: false },
      { id: "c", name: "C", color: "", agents: false },
    ]);
    const said = withGroups({ nodes: [{ group: "a" }, { group: "b" }, { group: "c" }] });
    expect((said as { groups: unknown }).groups).toEqual([
      { id: "a", name: "A", color: "coral", agents: true },
      { id: "b", name: "B", color: null, agents: false },
      { id: "c", name: "C", color: null, agents: false },
    ]);
  });

  it("gives an empty list when no node has a group", () => {
    setGroups(() => [{ id: "f1", name: "Work", color: null, agents: false }]);
    expect(withGroups({ nodes: [{ id: "n" }, { id: "m", group: 3 }, null] })).toEqual({
      nodes: [{ id: "n" }, { id: "m", group: 3 }, null],
      groups: [],
    });
  });

  it("gives an empty list once the groups were cleared", () => {
    setGroups(() => [{ id: "f1", name: "Work", color: null, agents: false }]);
    setGroups(null);
    expect((withGroups({ nodes: [{ group: "f1" }] }) as { groups: unknown }).groups).toEqual([]);
  });

  it("leaves a value that is no record with a nodes array as it is", () => {
    const list = [1];
    const nodeless = { nodes: "x" };
    expect(withGroups(null)).toBeNull();
    expect(withGroups(list)).toBe(list);
    expect(withGroups("x")).toBe("x");
    expect(withGroups({ id: "x" })).toEqual({ id: "x" });
    expect(withGroups(nodeless)).toBe(nodeless);
  });
});

describe("withNames", () => {
  it("gives a folder of the agents the name and the hue the window shows it with", () => {
    setGroups(() => [
      { id: "f1", name: "Work", color: "coral", agents: true },
      { id: "f2", name: "Home", color: null, agents: true },
    ]);
    const items = [{ id: "f1", name: "x" }, { id: "f2" }];
    expect(withNames({ items, next: null })).toEqual({
      items: [
        { id: "f1", name: "Work", color: "coral" },
        { id: "f2", name: "Home", color: null },
      ],
      next: null,
    });
  });

  it("leaves any other as it was read, for the window may not have read it again yet", () => {
    setGroups(() => [{ id: "f1", name: "Work", color: "teal", agents: false }]);
    const fresh = { items: [{ id: "f1", name: "Office", color: "orange" }], next: null };
    expect(withNames(fresh)).toEqual(fresh);
  });

  it("leaves what the window does not know, and values that are no list, as they are", () => {
    setGroups(() => [{ id: "f1", name: "Work", color: null, agents: false }]);
    const unknown = { id: "zz", name: "Kept" };
    const odd = { items: [unknown, null, "x", { id: 3 }], next: null };
    expect(withNames(odd)).toEqual(odd);
    const record = { id: "f1" };
    expect(withNames(record)).toBe(record);
    const list = [{ id: "f1" }];
    expect(withNames(list)).toBe(list);
    expect(withNames(null)).toBeNull();
  });

  it("is what tasks.listLists and docs.listFolders go through", () => {
    setGroups(() => [{ id: "f1", name: "Work", color: null, agents: true }]);
    for (const method of ["tasks.listLists", "docs.listFolders"]) {
      expect(seen(method, { items: [{ id: "f1" }], next: null })).toEqual({
        items: [{ id: "f1", name: "Work", color: null }],
        next: null,
      });
    }
  });
});

describe("withAddress", () => {
  it("gives a task its tisty link without asking anyone", async () => {
    expect(await withAddress({ kind: "task", id: "t1" })).toEqual({
      kind: "task",
      id: "t1",
      address: "tisty://task?id=t1",
    });
    expect(address).not.toHaveBeenCalled();
  });

  it.each(["doc", "page"])("asks the address of a %s", async (kind) => {
    address.mockResolvedValue("tisty://doc?file=d1");
    expect(await withAddress({ kind, id: "d1", title: "T" })).toEqual({
      kind,
      id: "d1",
      title: "T",
      address: "tisty://doc?file=d1",
    });
    expect(address).toHaveBeenCalledWith("d1");
  });

  it("returns the card unchanged when the address is refused", async () => {
    address.mockRejectedValue("missing");
    const card = { kind: "doc", id: "d1" };
    expect(await withAddress(card)).toBe(card);
  });

  it("leaves other kinds and bad values as they are", async () => {
    const tag = { kind: "tag", id: "x" };
    const noId = { kind: "task" };
    const numeric = { kind: "task", id: 4 };
    expect(await withAddress(tag)).toBe(tag);
    expect(await withAddress(noId)).toBe(noId);
    expect(await withAddress(numeric)).toBe(numeric);
    expect(await withAddress(null)).toBeNull();
    expect(await withAddress("x")).toBe("x");
    expect(address).not.toHaveBeenCalled();
  });
});

describe("seen", () => {
  it("routes links.getNetwork to the groups and links.getCard to the address", async () => {
    setGroups(() => [{ id: "f1", name: "Work", color: null, agents: false }]);
    expect(seen("links.getNetwork", { nodes: [{ group: "f1" }] })).toEqual({
      nodes: [{ group: "f1" }],
      groups: [{ id: "f1", name: "Work", color: null, agents: false }],
    });
    expect(await seen("links.getCard", { kind: "task", id: "t" })).toEqual({
      kind: "task",
      id: "t",
      address: "tisty://task?id=t",
    });
  });

  it("leaves any other method untouched", () => {
    const value = { nodes: [], kind: "task", id: "t" };
    expect(seen("tasks.list", value)).toBe(value);
    expect(seen("links.near", value)).toBe(value);
  });
});
