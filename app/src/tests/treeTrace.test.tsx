import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Filed, Folded, Papers } from "../core";
import { adopt, t } from "../locales";
import Tree from "../ui/Tree";
import TraceRow, { type Shelf, shelvesOf } from "../ui/TreeTrace";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: () => Promise.resolve([]),
}));

const folder = (id: string, name: string, parent: string | null = null): Folded => ({
  id,
  name,
  parent,
  icon: null,
  color: null,
  holds: 0,
  archived: false,
  away: false,
});

const doc = (id: string, title: string, at: string | null, more: Partial<Filed> = {}): Filed => ({
  id,
  file: `f-${id}`,
  title,
  folder: at,
  archived: true,
  away: true,
  ...more,
});

const FOLDERS = [folder("a", "alpha"), folder("b", "beta", "a"), folder("c", "gamma", "b")];
const namedFolder = (id: string) => FOLDERS.find((one) => one.id === id);
const lineTo = (id: string | null): string[] => {
  const found = FOLDERS.find((one) => one.id === id);
  return found ? [...lineTo(found.parent), found.id] : [];
};
const pathOf = (one: Filed) => lineTo(one.folder);
const shown = (one: Folded) => one.name.toUpperCase();

const build = (docs: Filed[]) => shelvesOf(docs, pathOf, namedFolder, shown);
const keys = (shelf: Shelf): string[] => shelf.nodes.map((one) => one.key);

describe("shelvesOf", () => {
  it("gives nothing for no documents", () => {
    const top = build([]);
    expect(top.nodes).toEqual([]);
    expect(top.docs).toEqual([]);
  });

  it("keeps a document with no folder at the top", () => {
    const loose = doc("1", "Loose", null);
    const top = build([loose]);
    expect(top.docs).toEqual([loose]);
    expect(top.nodes).toEqual([]);
  });

  it("nests the folders a document hung from, each under the one above, with the name it shows", () => {
    const deep = doc("1", "Deep", "c");
    const top = build([deep]);
    expect(keys(top)).toEqual(["a"]);
    const [alpha] = top.nodes;
    expect(alpha.name).toBe("ALPHA");
    expect(alpha.folder?.id).toBe("a");
    expect(keys(alpha)).toEqual(["a/b"]);
    expect(keys(alpha.nodes[0])).toEqual(["a/b/c"]);
    expect(alpha.nodes[0].nodes[0].docs).toEqual([deep]);
    expect(alpha.docs).toEqual([]);
  });

  it("shares the folders two documents have in common and splits where they part", () => {
    const one = doc("1", "One", "b");
    const two = doc("2", "Two", "c");
    const top = build([one, two]);
    expect(keys(top)).toEqual(["a"]);
    const beta = top.nodes[0].nodes[0];
    expect(beta.docs).toEqual([one]);
    expect(keys(beta)).toEqual(["a/b/c"]);
    expect(beta.nodes[0].docs).toEqual([two]);
  });

  it("keeps the documents of a folder apart from its subfolders, in the order they came", () => {
    const first = doc("1", "First", "a");
    const second = doc("2", "Second", "b");
    const third = doc("3", "Third", "a");
    const alpha = build([first, second, third]).nodes[0];
    expect(alpha.docs).toEqual([first, third]);
    expect(keys(alpha)).toEqual(["a/b"]);
  });

  it("keeps the order in which the folders were first met", () => {
    const top = build([doc("1", "x", "b"), doc("2", "y", "a")]);
    expect(keys(top)).toEqual(["a"]);
    const other = [folder("z", "zeta"), ...FOLDERS];
    const two = shelvesOf(
      [doc("1", "x", "z"), doc("2", "y", "a")],
      (one) => (one.folder === "z" ? ["z"] : lineTo(one.folder)),
      (id) => other.find((one) => one.id === id),
      shown,
    );
    expect(keys(two)).toEqual(["z", "a"]);
  });

  it("draws a chain of folders that are gone from the names the document remembers", () => {
    const lost = doc("1", "Lost", null, { folderWas: ["old", "deeper"] });
    const top = build([lost]);
    expect(keys(top)).toEqual(["lost:old"]);
    const [old] = top.nodes;
    expect(old.name).toBe("old");
    expect(old.folder).toBeUndefined();
    expect(keys(old)).toEqual(["lost:old/deeper"]);
    expect(old.nodes[0].docs).toEqual([lost]);
  });

  it("encodes the key of a lost folder and keeps its name as it was written", () => {
    const top = build([doc("1", "Lost", null, { folderWas: ['a"b', "c\\"] })]);
    expect(keys(top)).toEqual(["lost:a%22b"]);
    expect(top.nodes[0].name).toBe('a"b');
    expect(keys(top.nodes[0])).toEqual(["lost:a%22b/c%5C"]);
    expect(top.nodes[0].nodes[0].name).toBe("c\\");
  });

  it("shares the lost chains two documents remember in common", () => {
    const top = build([
      doc("1", "One", null, { folderWas: ["old"] }),
      doc("2", "Two", null, { folderWas: ["old", "deeper"] }),
    ]);
    expect(keys(top)).toEqual(["lost:old"]);
    expect(top.nodes[0].docs).toHaveLength(1);
    expect(keys(top.nodes[0])).toEqual(["lost:old/deeper"]);
  });

  it("skips a folder that cannot be found and hangs the document from the one that can", () => {
    const top = shelvesOf([doc("1", "Odd", "c")], () => ["ghost", "a"], namedFolder, shown);
    expect(keys(top)).toEqual(["ghost/a"]);
    expect(top.nodes[0].name).toBe("ALPHA");
  });

  it("hangs a document from the top when none of its folders can be found", () => {
    const odd = doc("1", "Odd", "x");
    const top = shelvesOf([odd], () => ["ghost"], namedFolder, shown);
    expect(top.nodes).toEqual([]);
    expect(top.docs).toEqual([odd]);
  });

  it("draws no lost chain for a document that still has its folder", () => {
    const top = build([doc("1", "Here", "a", { folderWas: ["old"] })]);
    expect(keys(top)).toEqual(["a"]);
  });
});

const TWO_DEEP: Papers = {
  folders: [folder("uno", "uno"), folder("dos", "dos", "uno")],
  docs: [doc("v", "Viejo", "dos")],
};

const shelf = () => within(screen.getByRole("list", { name: "Archived" }));
const turned = (name: RegExp) => shelf().getAllByRole("button", { name })[0];

const archivedOpen = () => {
  render(<Tree papers={TWO_DEEP} onOpen={vi.fn()} onFile={vi.fn()} />);
  fireEvent.click(screen.getByRole("button", { name: "Archived" }));
};

beforeEach(() => {
  adopt("en");
  document.elementFromPoint = () => null;
});

describe("the traces under Archived", () => {
  it("draws the folder an archived document hung from closed, with nothing of it below", () => {
    archivedOpen();
    const trace = shelf().getAllByRole("button", { name: "Open uno" });
    expect(trace.length).toBeGreaterThan(0);
    for (const one of trace) expect(one.getAttribute("aria-expanded")).toBe("false");
    expect(shelf().queryByRole("button", { name: /dos/ })).toBeNull();
    expect(shelf().queryByRole("button", { name: /^Viejo/ })).toBeNull();
  });

  it("opens one level at a time and shows the document at the bottom", () => {
    archivedOpen();
    fireEvent.click(turned(/^Open uno$/));
    expect(shelf().getAllByRole("button", { name: "Close uno" }).length).toBeGreaterThan(0);
    expect(shelf().getAllByRole("button", { name: "Open dos" }).length).toBeGreaterThan(0);
    expect(shelf().queryByRole("button", { name: /^Viejo/ })).toBeNull();

    fireEvent.click(turned(/^Open dos$/));
    expect(shelf().getByRole("button", { name: /^Viejo/ })).toBeTruthy();
  });

  it("opens from the mark on the left as well as from the name", () => {
    archivedOpen();
    fireEvent.click(shelf().getByRole("button", { name: "Open uno" }));
    expect(shelf().getByRole("button", { name: "Close uno" })).toBeTruthy();
    fireEvent.click(shelf().getByRole("button", { name: "Close uno" }));
    expect(shelf().getByRole("button", { name: "Open uno" })).toBeTruthy();
    fireEvent.click(shelf().getByRole("button", { name: "uno — path" }));
    expect(shelf().getByRole("button", { name: "Close uno" })).toBeTruthy();
    expect(shelf().getByRole("button", { name: "uno — path" }).getAttribute("aria-expanded")).toBe(
      "true",
    );
  });

  it("names the row of a trace by its folder and what it is, whether open or shut", () => {
    archivedOpen();
    expect(shelf().getByRole("button", { name: "uno — path" })).toBeTruthy();
    fireEvent.click(turned(/^Open uno$/));
    expect(shelf().getByRole("button", { name: "uno — path" })).toBeTruthy();
    expect(shelf().getByRole("button", { name: "dos — path" })).toBeTruthy();
  });

  it("says the name of a trace in Spanish", () => {
    adopt("es");
    render(<Tree papers={TWO_DEEP} onOpen={vi.fn()} onFile={vi.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: t("archived") }));
    const list = within(screen.getByRole("list", { name: t("archived") }));
    expect(list.getByRole("button", { name: "uno — camino" })).toBeTruthy();
  });

  it("closes a trace and hides what was under it, keeping the open state of the one below", () => {
    archivedOpen();
    fireEvent.click(turned(/^Open uno$/));
    fireEvent.click(turned(/^Open dos$/));
    fireEvent.click(turned(/^Close uno$/));
    expect(shelf().queryByRole("button", { name: /^Viejo/ })).toBeNull();
    expect(shelf().queryByRole("button", { name: /dos/ })).toBeNull();

    fireEvent.click(turned(/^Open uno$/));
    expect(shelf().getByRole("button", { name: /^Viejo/ })).toBeTruthy();
  });

  it("opens with ArrowRight and closes with ArrowLeft from the row of the trace", () => {
    archivedOpen();
    const row = () => shelf().getByRole("button", { name: "uno — path" });
    row().focus();
    fireEvent.keyDown(row(), { key: "ArrowRight" });
    expect(row().getAttribute("aria-expanded")).toBe("true");
    expect(shelf().getByRole("button", { name: "Open dos" })).toBeTruthy();

    fireEvent.keyDown(row(), { key: "ArrowRight" });
    expect(row().getAttribute("aria-expanded")).toBe("true");

    fireEvent.keyDown(row(), { key: "ArrowLeft" });
    expect(row().getAttribute("aria-expanded")).toBe("false");
    expect(shelf().queryByRole("button", { name: /dos/ })).toBeNull();

    fireEvent.keyDown(row(), { key: "ArrowLeft" });
    expect(row().getAttribute("aria-expanded")).toBe("false");
  });

  it("leaves the other keys to the tree, which walks the rows with the arrows", () => {
    archivedOpen();
    const row = shelf().getByRole("button", { name: "uno — path" });
    row.focus();
    fireEvent.keyDown(row, { key: "ArrowDown" });
    expect(row.getAttribute("aria-expanded")).toBe("false");
    expect(shelf().getByRole("button", { name: "uno — path" })).toBeTruthy();
  });

  it("draws the vertical line of an open trace at the spine plus its depth", () => {
    const { container } = render(
      <ul>
        <TraceRow
          id="trace:x"
          name="x"
          mark={<span />}
          why="w"
          depth={2}
          step={12}
          spine={20}
          closed={false}
          onTurn={vi.fn()}
          rowOf={() => ({})}
        >
          <li>inside</li>
        </TraceRow>
      </ul>,
    );
    const line = container.querySelector<HTMLElement>("span[aria-hidden].w-px");
    expect(line?.style.left).toBe("44px");
    expect(screen.getByText("inside")).toBeTruthy();
  });

  it("draws no vertical line for a closed trace", () => {
    const { container } = render(
      <ul>
        <TraceRow
          id="trace:x"
          name="x"
          mark={<span />}
          why="w"
          depth={0}
          step={12}
          spine={20}
          closed
          onTurn={vi.fn()}
          rowOf={() => ({})}
        >
          <li>inside</li>
        </TraceRow>
      </ul>,
    );
    expect(container.querySelector("span[aria-hidden].w-px")).toBeNull();
    expect(screen.queryByText("inside")).toBeNull();
  });

  it("draws a folder that was deleted as a trace that folds the same way", () => {
    render(
      <Tree
        papers={{ folders: [], docs: [doc("v", "Perdido", null, { folderWas: ["borrada"] })] }}
        onOpen={vi.fn()}
        onFile={vi.fn()}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Archived" }));
    expect(shelf().queryByRole("button", { name: /^Perdido/ })).toBeNull();
    fireEvent.click(turned(/^Open borrada$/));
    expect(shelf().getByRole("button", { name: /^Perdido/ })).toBeTruthy();
    fireEvent.click(turned(/^Close borrada$/));
    expect(shelf().queryByRole("button", { name: /^Perdido/ })).toBeNull();
  });

  it("shows everything open while the tree is unfolded", () => {
    render(<Tree papers={TWO_DEEP} onOpen={vi.fn()} onFile={vi.fn()} unfolded />);
    fireEvent.click(screen.getByRole("button", { name: "Archived" }));
    expect(shelf().getByRole("button", { name: /^Viejo/ })).toBeTruthy();
    expect(shelf().getAllByRole("button", { name: "Close uno" }).length).toBeGreaterThan(0);
  });

  it("folds a trace of a deleted folder whose name has a quote, without breaking the tree", () => {
    const name = 'a"b';
    render(
      <Tree
        papers={{ folders: [], docs: [doc("v", "Perdido", null, { folderWas: [name] })] }}
        onOpen={vi.fn()}
        onFile={vi.fn()}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Archived" }));
    const row = () => shelf().getByRole("button", { name: `${name} — path` });
    expect(row().textContent).toContain(name);
    row().focus();
    expect(() => fireEvent.keyDown(row(), { key: "ArrowRight" })).not.toThrow();
    expect(row().getAttribute("aria-expanded")).toBe("true");
    expect(shelf().getByRole("button", { name: /^Perdido/ })).toBeTruthy();
    expect(() => fireEvent.keyDown(row(), { key: "ArrowLeft" })).not.toThrow();
    expect(row().getAttribute("aria-expanded")).toBe("false");
    expect(row().textContent).toContain(name);
    expect(() => fireEvent.click(row())).not.toThrow();
    expect(shelf().getByRole("button", { name: /^Perdido/ })).toBeTruthy();
  });
});
