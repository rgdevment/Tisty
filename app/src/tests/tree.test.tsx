import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { Papers } from "../core";
import Tree from "../ui/Tree";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: () => Promise.resolve([["work", "💼"]]),
}));

const papers: Papers = {
  folders: [
    {
      id: "01F",
      name: "trabajo",
      parent: null,
      icon: "work",
      holds: 3,
      archived: false,
      away: false,
    },
    {
      id: "01G",
      name: "corporativo",
      parent: "01F",
      icon: null,
      holds: 1,
      archived: false,
      away: false,
    },
    {
      id: "01H",
      name: "personal",
      parent: null,
      icon: null,
      holds: 0,
      archived: false,
      away: false,
    },
  ],
  docs: [
    { id: "01A", file: "a3f1-0001", title: "Compras", folder: "01F", archived: false, away: false },
    {
      id: "01B",
      file: "a3f1-0002",
      title: "Contrato",
      folder: "01G",
      archived: false,
      away: false,
    },
    { id: "01C", file: "a3f1-0003", title: "Suelto", folder: null, archived: false, away: false },
    { id: "01D", file: "a3f1-0004", title: "", folder: null, archived: false, away: false },
    { id: "01E", file: "a3f1-0005", title: "Viejo", folder: "01F", archived: true, away: true },
    {
      id: "01J",
      file: "a3f1-0006",
      title: "",
      folder: null,
      archived: false,
      away: false,
      gone: true,
    },
  ],
};

/// The tree arrives folded, so anything a test wants to reach has to be opened first.
const unfoldAll = () => {
  for (let round = 0; round < 8; round += 1) {
    const shut = screen.queryAllByRole("button", { name: /^Open / });
    const shelf = screen
      .queryAllByRole("button", { name: "Archived" })
      .filter((one) => one.getAttribute("aria-expanded") === "false");
    if (shut.length === 0 && shelf.length === 0) return;
    const seen = new Set<string>();
    for (const one of [...shut, ...shelf]) {
      const holds = one.getAttribute("aria-controls");
      if (holds && seen.has(holds)) continue;
      if (holds) seen.add(holds);
      fireEvent.click(one);
    }
  }
};

const docsList = () => within(screen.getByRole("list", { name: "Documents" }));

const rail = (row: HTMLElement): HTMLElement => {
  const found = row.previousElementSibling as HTMLElement | null;
  if (!found) throw new Error("la fila no tiene carril delante");
  return found;
};

describe("the document tree", () => {
  const show = (onFile = vi.fn(), onOpen = vi.fn(), here?: string | null) => {
    const onFolderMenu = vi.fn();
    const onDocMenu = vi.fn();
    const onHere = vi.fn();
    const onMove = vi.fn();
    render(
      <Tree
        papers={papers}
        here={here}
        onOpen={onOpen}
        onFile={onFile}
        onHere={onHere}
        onMove={onMove}
        onFolderMenu={onFolderMenu}
        onDocMenu={onDocMenu}
      />,
    );
    unfoldAll();
    return { onFile, onOpen, onFolderMenu, onDocMenu, onHere, onMove };
  };

  it("arrives with every branch folded, however much it holds", () => {
    render(<Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />);

    expect(docsList().getByRole("button", { name: "Open trabajo" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Compras" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Suelto" })).toBeNull();
    expect(screen.getByRole("button", { name: "Archived" }).getAttribute("aria-expanded")).toBe(
      "false",
    );
  });

  it("keeps a whole folder on the shelf, with what it holds still inside it", () => {
    const shelved: Papers = {
      folders: [
        { id: "F1", name: "linio", parent: null, icon: null, holds: 2, archived: true, away: true },
        { id: "F2", name: "bob", parent: "F1", icon: null, holds: 1, archived: false, away: true },
        {
          id: "F3",
          name: "vivo",
          parent: null,
          icon: null,
          holds: 1,
          archived: false,
          away: false,
        },
      ],
      docs: [
        { id: "D1", file: "f1", title: "Contratos", folder: "F1", archived: false, away: true },
        { id: "D2", file: "f2", title: "Despliegue", folder: "F2", archived: false, away: true },
        { id: "D3", file: "f3", title: "Abierto", folder: "F3", archived: false, away: false },
        { id: "D4", file: "f4", title: "Suelto viejo", folder: null, archived: true, away: true },
      ],
    };
    render(<Tree papers={shelved} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "Archived" }));

    const shelf = within(screen.getByRole("list", { name: "Archived" }));
    expect(shelf.getByRole("button", { name: "Open linio" })).toBeTruthy();
    expect(shelf.getByRole("button", { name: /^Suelto viejo/ })).toBeTruthy();
    expect(shelf.queryByRole("button", { name: /vivo/ })).toBeNull();

    const tree = within(screen.getByRole("list", { name: "Documents" }));
    expect(tree.queryByRole("button", { name: /linio/ })).toBeNull();
    expect(tree.getByRole("button", { name: "Open vivo" })).toBeTruthy();
  });

  it("hangs each folder from the one it belongs to", () => {
    show();

    const work = docsList().getByRole("button", { name: "Close trabajo" });
    const inside = screen.getByRole("button", { name: "Close corporativo" });
    expect(inside.style.marginLeft).not.toBe(work.style.marginLeft);
  });

  it("starts a document to the right of the folder holding it", () => {
    show();
    const work = docsList().getByRole("button", { name: "Close trabajo" });
    const inside = screen.getByRole("button", { name: "Compras" });

    const folderText = parseInt(work.style.marginLeft, 10) + 12 + 6 + 21;
    const docText = parseInt(rail(inside).style.marginLeft, 10) + 12 + 6 + 12 + 6;

    expect(docText).toBeGreaterThan(folderText);
  });

  it("counts what hangs below a folder, not only what it holds", () => {
    show();

    expect(screen.getByRole("button", { name: "trabajo" }).textContent).toContain("3");
  });

  it("says whether a branch is open, for a reader that cannot see it", async () => {
    show();
    expect(
      docsList().getByRole("button", { name: "Close trabajo" }).getAttribute("aria-expanded"),
    ).toBe("true");

    await userEvent.click(docsList().getByRole("button", { name: "Close trabajo" }));

    expect(
      docsList().getByRole("button", { name: "Open trabajo" }).getAttribute("aria-expanded"),
    ).toBe("false");
  });

  it("picks a folder without folding it away", async () => {
    const { onHere } = show();

    await userEvent.click(screen.getByRole("button", { name: "trabajo" }));

    expect(onHere).toHaveBeenCalledWith("01F");
    expect(screen.getByRole("button", { name: "corporativo" })).toBeTruthy();
  });

  it("leaves the folding to the arrow beside the name", async () => {
    show();

    await userEvent.click(docsList().getByRole("button", { name: "Close trabajo" }));
    expect(screen.queryByRole("button", { name: "corporativo" })).toBeNull();

    await userEvent.click(docsList().getByRole("button", { name: "Open trabajo" }));
    expect(screen.getByRole("button", { name: "corporativo" })).toBeTruthy();
  });

  it("gives the icon back when the pointer leaves, not when the focus finally moves on", async () => {
    show();

    await userEvent.click(docsList().getByRole("button", { name: "Close trabajo" }));

    const chevron = docsList().getByRole("button", { name: "Open trabajo" }).lastElementChild;
    expect(chevron?.getAttribute("class")).toContain("group-has-[:focus-visible]/row:opacity-100");
    expect(chevron?.getAttribute("class")).not.toContain("group-focus-within");
  });

  it("says a folder is empty rather than leaving the gap unexplained", () => {
    show();

    expect(screen.getByText("empty")).toBeTruthy();
  });

  it("draws a guide down every folder standing open, whether or not you are in it", () => {
    const { container } = render(
      <Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />,
    );
    unfoldAll();

    expect(container.querySelectorAll("li.relative > span[aria-hidden].w-px").length).toBe(5);
  });

  it("says whose a paper is with one guide down the branch, and no elbow reaching across", () => {
    const { container } = render(
      <Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />,
    );
    unfoldAll();

    expect(container.querySelectorAll("span[aria-hidden].h-px")).toHaveLength(0);

    const guides = Array.from(
      container.querySelectorAll<HTMLElement>("li.relative > span[aria-hidden].w-px"),
    );
    expect(new Set(guides.map((one) => one.style.left))).toEqual(new Set(["17px", "32px"]));
  });

  it("draws the guides in the hairline, standing whether or not the pointer is near", () => {
    const { container } = render(
      <Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />,
    );
    unfoldAll();

    const guide = container.querySelector<HTMLElement>("li.relative > span[aria-hidden].w-px");
    expect(guide?.className).toContain("bg-hair");
    expect(guide?.className).not.toContain("opacity-0");
  });

  it("takes a folder's guide away with the branch it was drawing", async () => {
    const { container } = render(
      <Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />,
    );
    unfoldAll();

    await userEvent.click(docsList().getByRole("button", { name: "Close trabajo" }));

    expect(container.querySelectorAll("li.relative > span[aria-hidden].w-px").length).toBe(3);
  });

  it("steps six levels of folder in and keeps each one further along", () => {
    const deep: Papers = {
      folders: [
        { id: "1", name: "uno", parent: null, icon: null, holds: 0, archived: false, away: false },
        { id: "2", name: "dos", parent: "1", icon: null, holds: 0, archived: false, away: false },
        { id: "3", name: "tres", parent: "2", icon: null, holds: 0, archived: false, away: false },
        {
          id: "4",
          name: "cuatro",
          parent: "3",
          icon: null,
          holds: 0,
          archived: false,
          away: false,
        },
        { id: "5", name: "cinco", parent: "4", icon: null, holds: 0, archived: false, away: false },
        { id: "6", name: "seis", parent: "5", icon: null, holds: 0, archived: false, away: false },
      ],
      docs: [],
    };
    render(<Tree papers={deep} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />);
    unfoldAll();

    const left = (name: string) =>
      Number.parseFloat(
        screen.getByRole("button", { name: `Close ${name}` }).style.marginLeft.replace("px", ""),
      );

    expect(left("uno")).toBeLessThan(left("dos"));
    expect(left("dos")).toBeLessThan(left("tres"));
    expect(left("tres")).toBeLessThan(left("cuatro"));
    expect(left("cuatro")).toBeLessThan(left("cinco"));
    expect(left("cinco")).toBeLessThan(left("seis"));
  });

  it("folds unfiled away from its own arrow, and says so", async () => {
    show();
    expect(
      screen.getByRole("button", { name: "Close Unfiled" }).getAttribute("aria-expanded"),
    ).toBe("true");

    await userEvent.click(screen.getByRole("button", { name: "Close Unfiled" }));

    expect(screen.queryByRole("button", { name: "Suelto" })).toBeNull();
    expect(screen.getByRole("button", { name: "Open Unfiled" }).getAttribute("aria-expanded")).toBe(
      "false",
    );
  });

  it("picks unfiled from its name without folding it away", async () => {
    const { onHere } = show();

    await userEvent.click(screen.getByRole("button", { name: "Unfiled" }));

    expect(onHere).toHaveBeenCalledWith(undefined);
    expect(screen.getByRole("button", { name: "Suelto" })).toBeTruthy();
  });

  it("lets unfiled be picked like any other place", async () => {
    const { onHere } = show();

    await userEvent.click(screen.getByRole("button", { name: "Unfiled" }));

    expect(onHere).toHaveBeenCalledWith(undefined);
  });

  it("marks the place being looked at", () => {
    show(vi.fn(), vi.fn(), null);

    expect(screen.getByRole("button", { name: "Unfiled" }).getAttribute("aria-current")).toBe(
      "true",
    );
  });

  it("always offers somewhere for what is not filed", () => {
    show();

    expect(screen.getByText("Unfiled")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Suelto" })).toBeTruthy();
  });

  it("names a document that has nothing written in it yet", () => {
    show();

    const row = document.querySelector('[data-row="01D"]');

    expect(row?.getAttribute("aria-label")).toBe("Untitled");
    expect(row?.textContent).not.toMatch(/⚠/);
  });

  it("folds a branch away and brings it back", async () => {
    show();
    expect(screen.getByRole("button", { name: "corporativo" })).toBeTruthy();

    await userEvent.click(docsList().getByRole("button", { name: "Close trabajo" }));

    expect(screen.queryByRole("button", { name: "corporativo" })).toBeNull();

    await userEvent.click(docsList().getByRole("button", { name: "Open trabajo" }));

    expect(screen.getByRole("button", { name: "corporativo" })).toBeTruthy();
  });

  it("opens a document by the file a reference points at", async () => {
    const { onOpen } = show();

    await userEvent.click(screen.getByRole("button", { name: "Compras" }));

    expect(onOpen.mock.calls[0][0].file).toBe("a3f1-0001");
  });

  it("opens the folder menu from the keyboard, with no mouse anywhere", async () => {
    const { onFolderMenu } = show();
    screen.getByRole("button", { name: "corporativo" }).focus();

    await userEvent.keyboard("{Shift>}{F10}{/Shift}");

    expect(onFolderMenu.mock.calls[0][0].id).toBe("01G");
  });

  it("opens a menu on right click without the browser one", () => {
    const { onFolderMenu } = show();
    const row = screen.getByRole("button", { name: "trabajo" }).parentElement as HTMLElement;

    fireEvent.contextMenu(row, { clientX: 40, clientY: 90 });

    expect(onFolderMenu.mock.calls[0][0].id).toBe("01F");
    expect(onFolderMenu.mock.calls[0][1]).toEqual({ x: 40, y: 90 });
  });

  it("opens the document menu from the keyboard too", async () => {
    const { onDocMenu } = show();
    screen.getByRole("button", { name: "Compras" }).focus();

    await userEvent.keyboard("{Shift>}{F10}{/Shift}");

    expect(onDocMenu.mock.calls[0][0].id).toBe("01A");
  });

  it("opens a document menu on right click", () => {
    const { onDocMenu } = show();
    const row = screen.getByRole("button", { name: "Compras" }).parentElement as HTMLElement;

    fireEvent.contextMenu(row, { clientX: 12, clientY: 34 });

    expect(onDocMenu.mock.calls[0][0].id).toBe("01A");
  });

  it("moves a document into a folder with no mouse at all", async () => {
    const { onFile } = show();

    screen.getByRole("button", { name: "Compras" }).focus();
    await userEvent.keyboard("{Control>}x{/Control}");
    expect(screen.getByRole("status").textContent).toContain("Compras");

    screen.getByRole("button", { name: "personal" }).focus();
    await userEvent.keyboard("{Control>}v{/Control}");

    expect(onFile).toHaveBeenCalledWith("01A", "01H");
  });

  it("takes a document out of every folder onto unfiled with the keyboard", async () => {
    const { onFile } = show();

    screen.getByRole("button", { name: "Compras" }).focus();
    await userEvent.keyboard("{Control>}x{/Control}");
    screen.getByRole("button", { name: "Unfiled" }).focus();
    await userEvent.keyboard("{Control>}v{/Control}");

    expect(onFile).toHaveBeenCalledWith("01A", undefined);
  });

  it("nests a folder with the keyboard, and never inside itself", async () => {
    const { onMove } = show();

    screen.getByRole("button", { name: "personal" }).focus();
    await userEvent.keyboard("{Control>}x{/Control}");

    const lifted = screen.getByRole("button", { name: "personal, lifted" });
    lifted.focus();
    await userEvent.keyboard("{Control>}v{/Control}");

    expect(onMove).not.toHaveBeenCalled();

    screen.getByRole("button", { name: "trabajo" }).focus();
    await userEvent.keyboard("{Control>}v{/Control}");

    expect(onMove).toHaveBeenCalledWith("01H", "01F");
  });

  it("lets go of what it lifted when told to", async () => {
    const { onFile } = show();

    screen.getByRole("button", { name: "Compras" }).focus();
    await userEvent.keyboard("{Control>}x{/Control}");
    expect(screen.getByRole("status").textContent).toContain("press Ctrl+V, or Escape");
    await userEvent.keyboard("{Escape}");

    expect(screen.queryByRole("status")).toBeNull();

    screen.getByRole("button", { name: "personal" }).focus();
    await userEvent.keyboard("{Control>}v{/Control}");

    expect(onFile).not.toHaveBeenCalled();
  });

  it("walks the tree with the arrow keys", async () => {
    show();
    const work = screen.getByRole("button", { name: "trabajo" });
    work.focus();

    await userEvent.keyboard("{ArrowDown}");

    expect(document.activeElement).not.toBe(work);
    expect((document.activeElement as HTMLElement).dataset.row).toBeTruthy();
  });

  it("opens and closes a branch with the side arrows", async () => {
    show();
    screen.getByRole("button", { name: "trabajo" }).focus();

    await userEvent.keyboard("{ArrowLeft}");

    expect(screen.queryByRole("button", { name: "corporativo" })).toBeNull();

    screen.getByRole("button", { name: "trabajo" }).focus();
    await userEvent.keyboard("{ArrowRight}");

    expect(screen.getByRole("button", { name: "corporativo" })).toBeTruthy();
  });

  it("leaves no stray buttons in the rows", () => {
    show();

    expect(screen.queryByRole("button", { name: /More options/ })).toBeNull();
    expect(
      screen.getByRole("button", { name: "Compras" }).getAttribute("aria-keyshortcuts"),
    ).toContain("Shift+F10");
  });

  it("keeps what was archived out of its folder and in its own place", () => {
    show();

    expect(screen.getByRole("button", { name: "trabajo" }).textContent).toContain("3");
    expect(screen.getByRole("button", { name: /^Viejo/ })).toBeTruthy();
    expect(
      screen
        .getByRole("list", { name: "Documents" })
        .contains(screen.getByRole("button", { name: /^Viejo/ })),
    ).toBe(false);
  });

  it("folds the archived away, since that is the point of it", async () => {
    show();

    await userEvent.click(screen.getByRole("button", { name: "Archived" }));

    expect(screen.queryByRole("button", { name: /^Viejo/ })).toBeNull();
  });

  it("offers making something on the shelf itself, not only on a folder", () => {
    const onHereMenu = vi.fn();
    render(<Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} onHereMenu={onHereMenu} />);
    unfoldAll();

    fireEvent.contextMenu(screen.getByRole("button", { name: "Unfiled" }), {
      clientX: 5,
      clientY: 9,
    });

    expect(onHereMenu).toHaveBeenCalledWith({ x: 5, y: 9 });
  });

  it("never treats the unfiled shelf as a folder that can be renamed or deleted", async () => {
    const { onFolderMenu } = show();
    screen.getByRole("button", { name: "Unfiled" }).focus();

    await userEvent.keyboard("{Shift>}{F10}{/Shift}");

    expect(onFolderMenu).not.toHaveBeenCalled();
  });

  it("still shows a document whose file is not here, so it can be seen and removed", () => {
    show();

    const rows = screen.getAllByRole("button", { name: /untitled/i });

    expect(rows.length).toBe(2);
    expect(rows.some((one) => one.textContent?.includes("⚠"))).toBe(true);
  });

  it("marks only the one whose file is missing", () => {
    show();

    const marked = screen
      .getAllByRole("button", { name: /untitled/i })
      .filter((one) => one.textContent?.includes("⚠"));

    expect(marked).toHaveLength(1);
    expect(marked[0].querySelector("[title]")?.getAttribute("title")).toMatch(
      /not on this machine/i,
    );
  });
});

describe("a document with pages", () => {
  const withPages: Papers = {
    folders: papers.folders,
    docs: [
      ...papers.docs,
      { id: "01K", file: "a3f1-0007", title: "Actas", folder: "01F", archived: false, away: false },
      {
        id: "01L",
        file: "a3f1-0008",
        title: "Marzo",
        folder: "01F",
        pageOf: "01K",
        archived: false,
        away: false,
      },
      {
        id: "01M",
        file: "a3f1-0009",
        title: "Abril",
        folder: "01F",
        pageOf: "01K",
        archived: false,
        away: false,
      },
    ],
  };

  const show = () => {
    render(<Tree papers={withPages} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />);
    unfoldAll();
  };

  it("says how many pages it holds without being opened", () => {
    show();

    expect(screen.getByRole("button", { name: "Actas" }).textContent).toContain("2 pages");
  });

  it("keeps its pages inside until it is opened, and puts them back when it shuts", async () => {
    show();

    expect(screen.queryByRole("button", { name: "Marzo" })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Show the pages of Actas" }));
    expect(screen.getByRole("button", { name: "Marzo" })).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Hide the pages of Actas" }));
    expect(screen.queryByRole("button", { name: "Marzo" })).toBeNull();
  });

  it("keeps a page out of the folder that holds its document", async () => {
    show();
    await userEvent.click(screen.getByRole("button", { name: "Show the pages of Actas" }));

    const inside = rail(screen.getByRole("button", { name: "Compras" }));
    const page = rail(screen.getByRole("button", { name: "Marzo" }));
    expect(page.style.marginLeft).not.toBe(inside.style.marginLeft);
  });

  it("starts a document with pages exactly where one without them starts", () => {
    show();
    const plain = rail(screen.getByRole("button", { name: "Compras" }));
    const holds = rail(screen.getByRole("button", { name: "Actas" }));

    expect(holds.style.marginLeft).toBe(plain.style.marginLeft);
    expect(holds.className).toContain("w-[18px]");
    expect(plain.className).toContain("w-[18px]");
  });

  it("leaves a document with no pages exactly as it was", () => {
    show();

    expect(screen.queryByRole("button", { name: "Close Compras" })).toBeNull();
    expect(screen.getByRole("button", { name: "Compras" }).textContent).not.toContain("page");
  });

  it("makes the mark itself the button, so no column is added to hold an arrow", () => {
    show();
    const folding = rail(screen.getByRole("button", { name: "Actas" }));

    expect(folding.tagName).toBe("BUTTON");
    expect(folding.querySelectorAll("svg.glyph").length).toBe(2);
    expect(screen.getByRole("button", { name: "Actas" }).querySelector("svg.glyph")).toBeNull();
  });

  it("does not take a document dropped on a page, because a page holds none", async () => {
    const onPage = vi.fn();
    render(
      <Tree
        papers={withPages}
        onOpen={vi.fn()}
        onFile={vi.fn()}
        onPage={onPage}
        onHere={vi.fn()}
      />,
    );
    unfoldAll();
    await userEvent.click(screen.getByRole("button", { name: "Show the pages of Actas" }));
    const row = screen.getByRole("button", { name: "Marzo" }).closest("div") as HTMLElement;

    expect(row.dataset.drop).toBeUndefined();
    expect(onPage).not.toHaveBeenCalled();
  });

  it("does not let a page be dragged out from under its document", async () => {
    show();
    await userEvent.click(screen.getByRole("button", { name: "Show the pages of Actas" }));
    const page = screen.getByRole("button", { name: "Marzo" });
    fireEvent.pointerDown(page, { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 40 });

    expect(page.closest("div")?.className).not.toContain("opacity-45");
  });

  it("counts one page in the singular", () => {
    render(
      <Tree
        papers={{
          folders: [],
          docs: [
            {
              id: "01K",
              file: "a3f1-0007",
              title: "Actas",
              folder: null,
              archived: false,
              away: false,
            },
            {
              id: "01L",
              file: "a3f1-0008",
              title: "Marzo",
              folder: null,
              pageOf: "01K",
              archived: false,
              away: false,
            },
          ],
        }}
        onOpen={vi.fn()}
        onFile={vi.fn()}
        onHere={vi.fn()}
      />,
    );
    unfoldAll();

    expect(screen.getByRole("button", { name: "Actas" }).textContent).toContain("1 page");
  });

  it("keeps an archived page beside its document rather than loose in the archive", () => {
    render(
      <Tree
        papers={{
          folders: [],
          docs: [
            {
              id: "01K",
              file: "a3f1-0007",
              title: "Actas",
              folder: null,
              archived: true,
              away: true,
            },
            {
              id: "01L",
              file: "a3f1-0008",
              title: "Marzo",
              folder: null,
              pageOf: "01K",
              archived: true,
              away: true,
            },
          ],
        }}
        onOpen={vi.fn()}
        onFile={vi.fn()}
        onHere={vi.fn()}
      />,
    );
    unfoldAll();

    const archive = screen.getByRole("list", { name: "Archived" });
    expect(archive.querySelectorAll(":scope > li").length).toBe(1);
    expect(screen.queryByRole("button", { name: "Marzo" })).toBeNull();
  });

  it("does not offer to cut a page out from under its document", async () => {
    render(<Tree papers={withPages} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />);
    unfoldAll();
    await userEvent.click(screen.getByRole("button", { name: "Show the pages of Actas" }));
    const page = screen.getByRole("button", { name: "Marzo" });

    expect(page.getAttribute("aria-keyshortcuts")).toBe("Shift+F10");
    page.focus();
    await userEvent.keyboard("{Control>}x{/Control}");

    expect(screen.queryByRole("status")).toBeNull();
  });

  it("arrives shut, and opens itself only on the page being read", () => {
    const { rerender } = render(
      <Tree papers={withPages} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />,
    );
    unfoldAll();
    expect(screen.queryByRole("button", { name: "Marzo" })).toBeNull();
    expect(
      screen.getByRole("button", { name: "Show the pages of Actas" }).getAttribute("aria-expanded"),
    ).toBe("false");

    rerender(
      <Tree
        papers={withPages}
        open="a3f1-0008"
        onOpen={vi.fn()}
        onFile={vi.fn()}
        onHere={vi.fn()}
      />,
    );
    unfoldAll();

    expect(screen.getByRole("button", { name: "Marzo" })).toBeTruthy();
  });

  it("keeps the archive within reach of the arrow keys", async () => {
    render(<Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />);
    unfoldAll();
    const away = screen.getByRole("button", { name: /^Viejo/ });

    away.focus();
    await userEvent.keyboard("{ArrowUp}");

    expect(document.activeElement).not.toBe(away);
  });
});

describe("putting folders and documents in the order you want", () => {
  const shown = (onMove = vi.fn(), onFile = vi.fn(), onPage = vi.fn()) => {
    const { container } = render(
      <Tree
        papers={papers}
        onOpen={vi.fn()}
        onFile={onFile}
        onPage={onPage}
        onHere={vi.fn()}
        onMove={onMove}
        onFolderMenu={vi.fn()}
        onDocMenu={vi.fn()}
      />,
    );
    unfoldAll();
    return { container, onMove, onFile, onPage };
  };

  const boxed = (at: HTMLElement, top: number) => {
    at.getBoundingClientRect = () =>
      ({ top, height: 30, left: 0, right: 200, bottom: top + 30, width: 200 }) as DOMRect;
  };

  const rowFor = (container: HTMLElement, id: string) =>
    container.querySelector<HTMLElement>(`[data-drop="${id}"]`) as HTMLElement;

  const dragged = (from: HTMLElement, onto: HTMLElement, y: number) => {
    boxed(onto, 100);
    const was = document.elementFromPoint;
    document.elementFromPoint = () => onto;
    fireEvent.pointerDown(from, { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 40 });
    fireEvent.pointerUp(window, { clientX: 0, clientY: y });
    document.elementFromPoint = was;
  };

  const handle = (container: HTMLElement, name: string) =>
    within(container).getByRole("button", { name }) as HTMLElement;

  it("drops a folder above another and says which one it goes before", () => {
    const { container, onMove } = shown();

    dragged(handle(container, "personal"), rowFor(container, "01F"), 104);

    expect(onMove).toHaveBeenCalledWith("01H", undefined, "01F");
  });

  it("drops a folder below the last one, which is how a row reaches the end", () => {
    const { container, onMove } = shown();

    dragged(handle(container, "trabajo"), rowFor(container, "01H"), 126);

    expect(onMove).toHaveBeenCalledWith("01F", undefined, undefined);
  });

  it("does nothing when a row is dropped back into the place it already holds", () => {
    const { container, onMove } = shown();

    dragged(handle(container, "personal"), rowFor(container, "01F"), 126);

    expect(onMove).not.toHaveBeenCalled();
  });

  it("hangs a folder from the one it was dropped into", () => {
    const { container, onMove } = shown();

    dragged(handle(container, "personal"), rowFor(container, "01F"), 115);

    expect(onMove).toHaveBeenCalledWith("01H", "01F", undefined);
  });

  it("does nothing when a row is dropped on itself", () => {
    const { container, onMove } = shown();

    dragged(handle(container, "trabajo"), rowFor(container, "01F"), 104);

    expect(onMove).not.toHaveBeenCalled();
  });

  it("does not move anything on a press that never travelled", () => {
    const { container, onMove } = shown();
    const onto = rowFor(container, "01F");
    boxed(onto, 100);
    const was = document.elementFromPoint;
    document.elementFromPoint = () => onto;

    fireEvent.pointerDown(handle(container, "personal"), { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerUp(window, { clientX: 1, clientY: 1 });
    document.elementFromPoint = was;

    expect(onMove).not.toHaveBeenCalled();
  });

  it("carries nothing on a right-hand press, which is for the menu", () => {
    const { container, onMove } = shown();
    const onto = rowFor(container, "01F");
    boxed(onto, 100);
    const was = document.elementFromPoint;
    document.elementFromPoint = () => onto;

    fireEvent.pointerDown(handle(container, "personal"), { button: 2, clientX: 0, clientY: 0 });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 40 });
    fireEvent.pointerUp(window, { clientX: 0, clientY: 104 });
    document.elementFromPoint = was;

    expect(onMove).not.toHaveBeenCalled();
  });

  it("files a document into the folder it was dropped into", () => {
    const { container, onFile } = shown();

    dragged(handle(container, "Suelto"), rowFor(container, "01F"), 115);

    expect(onFile).toHaveBeenCalledWith("01C", "01F", undefined);
  });

  it("takes a document dropped on the middle of another as a page of it", () => {
    const { container, onFile, onPage } = shown();

    dragged(handle(container, "Suelto"), rowFor(container, "01A"), 115);

    expect(onPage).toHaveBeenCalledWith("01C", "01A");
    expect(onFile).not.toHaveBeenCalled();
  });

  it("orders a document against another instead of making it a page, at the edge", () => {
    const { container, onFile, onPage } = shown();

    dragged(handle(container, "Suelto"), rowFor(container, "01A"), 104);

    expect(onFile).toHaveBeenCalledWith("01C", "01F", "01A");
    expect(onPage).not.toHaveBeenCalled();
  });

  it("takes a folder dropped on a document into the folder that document sits in", () => {
    const { container, onMove } = shown();

    dragged(handle(container, "personal"), rowFor(container, "01A"), 115);

    expect(onMove).toHaveBeenCalledWith("01H", "01F", undefined);
  });

  it("does not open the document it just finished dragging", () => {
    const onOpen = vi.fn();
    const { container } = render(
      <Tree papers={papers} onOpen={onOpen} onFile={vi.fn()} onHere={vi.fn()} onMove={vi.fn()} />,
    );
    unfoldAll();
    const row = within(container).getByRole("button", { name: "Suelto" }) as HTMLElement;
    const onto = container.querySelector<HTMLElement>('[data-drop="01F"]') as HTMLElement;
    boxed(onto, 100);
    const was = document.elementFromPoint;
    document.elementFromPoint = () => onto;

    fireEvent.pointerDown(row, { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 40 });
    fireEvent.pointerUp(window, { clientX: 0, clientY: 115 });
    fireEvent.click(row);
    document.elementFromPoint = was;

    expect(onOpen).not.toHaveBeenCalled();
  });

  it("still opens a document on a plain press that never moved", () => {
    const onOpen = vi.fn();
    const { container } = render(
      <Tree papers={papers} onOpen={onOpen} onFile={vi.fn()} onHere={vi.fn()} onMove={vi.fn()} />,
    );
    unfoldAll();
    const row = within(container).getByRole("button", { name: "Suelto" }) as HTMLElement;

    fireEvent.pointerDown(row, { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerUp(window, { clientX: 0, clientY: 0 });
    fireEvent.click(row);

    expect(onOpen).toHaveBeenCalled();
  });

  it("carries nothing on a control-click, which is how macOS asks for the menu", () => {
    const { container, onMove } = shown();
    const onto = rowFor(container, "01F");
    boxed(onto, 100);
    const was = document.elementFromPoint;
    document.elementFromPoint = () => onto;

    fireEvent.pointerDown(handle(container, "personal"), {
      button: 0,
      ctrlKey: true,
      clientX: 0,
      clientY: 0,
    });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 40 });
    fireEvent.pointerUp(window, { clientX: 0, clientY: 104 });
    document.elementFromPoint = was;

    expect(onMove).not.toHaveBeenCalled();
  });

  it("does not eat the next click on a row the drag never touched", async () => {
    const onOpen = vi.fn();
    const { container } = render(
      <Tree papers={papers} onOpen={onOpen} onFile={vi.fn()} onHere={vi.fn()} onMove={vi.fn()} />,
    );
    unfoldAll();
    const onto = container.querySelector<HTMLElement>('[data-drop="01F"]') as HTMLElement;
    boxed(onto, 100);
    const was = document.elementFromPoint;
    document.elementFromPoint = () => onto;

    const dragging = within(container).getByRole("button", { name: "Suelto" }) as HTMLElement;
    fireEvent.pointerDown(dragging, { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 40 });
    fireEvent.pointerUp(window, { clientX: 0, clientY: 115 });
    document.elementFromPoint = was;

    const next = within(container).getByRole("button", { name: "Compras" });
    fireEvent.pointerDown(next, { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerUp(window, { clientX: 0, clientY: 0 });
    fireEvent.click(next);

    expect(onOpen).toHaveBeenCalled();
  });

  it("rolls the list while the pointer rests against its edge", () => {
    const { container } = render(
      <div className="scroller">
        <Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} onMove={vi.fn()} />
      </div>,
    );
    unfoldAll();
    const sheet = container.querySelector<HTMLElement>(".scroller") as HTMLElement;
    sheet.getBoundingClientRect = () =>
      ({ top: 0, bottom: 600, height: 600, left: 0, right: 200, width: 200 }) as DOMRect;
    Object.defineProperty(sheet, "scrollTop", { value: 0, writable: true });

    const frames: ((now: number) => void)[] = [];
    vi.stubGlobal("requestAnimationFrame", (fn: (now: number) => void) => {
      frames.push(fn);
      return frames.length;
    });
    vi.stubGlobal("cancelAnimationFrame", () => {});
    const seen = document.elementFromPoint;
    document.elementFromPoint = () => null;

    let clock = 1000;
    const tick = () => {
      clock += 16;
      for (const one of frames.splice(0)) one(clock);
    };

    const row = within(sheet).getByRole("button", { name: "personal" }) as HTMLElement;
    fireEvent.pointerDown(row, { button: 0, clientX: 0, clientY: 300 });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 596 });
    tick();
    tick();

    expect(sheet.scrollTop).toBeGreaterThan(0);

    const rolled = sheet.scrollTop;
    fireEvent.pointerUp(window, { clientX: 0, clientY: 596 });
    tick();
    expect(sheet.scrollTop).toBe(rolled);

    vi.unstubAllGlobals();
    document.elementFromPoint = seen;
  });

  it("lets go of what it was carrying when Escape is pressed", () => {
    const { container, onMove } = shown();
    const onto = rowFor(container, "01F");
    boxed(onto, 100);
    const was = document.elementFromPoint;
    document.elementFromPoint = () => onto;

    fireEvent.pointerDown(handle(container, "personal"), { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 115 });
    expect(onto.className).toContain("bg-accent-soft");

    fireEvent.keyDown(window, { key: "Escape" });
    expect(onto.className).not.toContain("bg-accent-soft");

    fireEvent.pointerUp(window, { clientX: 0, clientY: 115 });
    document.elementFromPoint = was;

    expect(onMove).not.toHaveBeenCalled();
  });

  it("does not offer a folder a place inside its own child", () => {
    const { container, onMove } = shown();
    const kid = rowFor(container, "01G");
    expect(kid.dataset.dropLine).toBe("01F");
    boxed(kid, 100);
    const was = document.elementFromPoint;
    document.elementFromPoint = () => kid;

    fireEvent.pointerDown(handle(container, "trabajo"), { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 115 });
    expect(kid.className).not.toContain("bg-accent-soft");

    fireEvent.pointerUp(window, { clientX: 0, clientY: 115 });
    document.elementFromPoint = was;

    expect(onMove).not.toHaveBeenCalled();
  });

  it("does not open the row when a cancelled drag is let go over it", () => {
    const onOpen = vi.fn();
    const { container } = render(
      <Tree papers={papers} onOpen={onOpen} onFile={vi.fn()} onHere={vi.fn()} onMove={vi.fn()} />,
    );
    unfoldAll();
    const row = within(container).getByRole("button", { name: "Compras" }) as HTMLElement;
    const onto = container.querySelector<HTMLElement>('[data-drop="01F"]') as HTMLElement;
    boxed(onto, 100);
    const was = document.elementFromPoint;
    document.elementFromPoint = () => onto;

    fireEvent.pointerDown(row, { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 40 });
    fireEvent.keyDown(window, { key: "Escape" });
    fireEvent.pointerUp(window, { clientX: 0, clientY: 40 });
    fireEvent.click(row);
    document.elementFromPoint = was;

    expect(onOpen).not.toHaveBeenCalled();
  });

  it("puts down what the keyboard was holding when the pointer picks something up", () => {
    const onFile = vi.fn();
    render(
      <Tree papers={papers} onOpen={vi.fn()} onFile={onFile} onHere={vi.fn()} onMove={vi.fn()} />,
    );
    unfoldAll();
    const loose = screen.getByRole("button", { name: "Suelto" });
    loose.focus();
    fireEvent.keyDown(loose, { key: "x", ctrlKey: true });
    expect(screen.getByRole("status").textContent).toContain("Suelto");

    fireEvent.pointerDown(screen.getByRole("button", { name: "Contrato" }), {
      button: 0,
      clientX: 0,
      clientY: 0,
    });

    expect(screen.queryByRole("status")).toBeNull();
  });

  it("lifts a row with Ctrl+X pressed on a layout that writes no Latin letters", () => {
    render(
      <Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} onMove={vi.fn()} />,
    );
    unfoldAll();
    const loose = screen.getByRole("button", { name: "Suelto" });
    loose.focus();
    fireEvent.keyDown(loose, { key: "ч", code: "KeyX", ctrlKey: true });

    expect(screen.getByRole("status").textContent).toContain("Suelto");
  });

  it("does not take a document dropped among the archived", () => {
    const { container } = shown();
    const row = container.querySelector<HTMLElement>('[data-drop="01E"]');

    expect(row).toBeNull();
  });

  it("marks again when the list slides under a pointer that never moved", () => {
    const { container } = shown();
    const first = rowFor(container, "01F");
    const other = rowFor(container, "01H");
    boxed(first, 100);
    boxed(other, 100);
    const was = document.elementFromPoint;
    document.elementFromPoint = () => first;

    fireEvent.pointerDown(handle(container, "Suelto"), { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 115 });
    expect(first.className).toContain("bg-accent-soft");

    document.elementFromPoint = () => other;
    fireEvent.scroll(window);

    expect(first.className).not.toContain("bg-accent-soft");
    expect(other.className).toContain("bg-accent-soft");

    fireEvent.pointerUp(window, { clientX: 0, clientY: 115 });
    document.elementFromPoint = was;
  });

  it("marks the row it would drop into while the pointer is over it", () => {
    const { container } = shown();
    const onto = rowFor(container, "01F");
    boxed(onto, 100);
    const was = document.elementFromPoint;
    document.elementFromPoint = () => onto;

    fireEvent.pointerDown(handle(container, "personal"), { button: 0, clientX: 0, clientY: 0 });
    fireEvent.pointerMove(window, { clientX: 0, clientY: 115 });
    expect(onto.className).toContain("bg-accent-soft");

    fireEvent.pointerUp(window, { clientX: 0, clientY: 115 });
    expect(onto.className).not.toContain("bg-accent-soft");
    document.elementFromPoint = was;
  });
});

describe("the brainstorm", () => {
  it("sits above every folder and is not repeated among the loose documents", () => {
    render(
      <Tree papers={papers} pinned="a3f1-0003" unfolded onOpen={() => {}} onFile={() => {}} />,
    );

    const tree = screen.getByRole("list", { name: "Documents" });
    const rows = within(tree).getAllByRole("listitem");
    expect(within(rows[0]).getByText("Ideas")).toBeTruthy();
    expect(within(tree).getAllByText("Ideas")).toHaveLength(1);
    expect(within(tree).queryByText("Suelto")).toBeNull();
  });

  it("counts the ideas still waiting beside its name, and says nothing when there are none", () => {
    const { rerender } = render(
      <Tree
        papers={papers}
        pinned="a3f1-0003"
        ideas={3}
        unfolded
        onOpen={() => {}}
        onFile={() => {}}
      />,
    );

    expect(screen.getByTitle("3 ideas waiting to be sorted out").textContent).toBe("3");
    rerender(
      <Tree
        papers={papers}
        pinned="a3f1-0003"
        ideas={0}
        unfolded
        onOpen={() => {}}
        onFile={() => {}}
      />,
    );
    expect(screen.queryByTitle(/ideas waiting/)).toBeNull();
  });

  it("is not pinned when it was put away", () => {
    render(
      <Tree papers={papers} pinned="a3f1-0005" unfolded onOpen={() => {}} onFile={() => {}} />,
    );

    const tree = screen.getByRole("list", { name: "Documents" });
    expect(within(tree).queryByText("Viejo")).toBeNull();
  });
});
