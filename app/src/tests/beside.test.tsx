import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useEffect, useState } from "react";
import { wordsIn as worded } from "tisty-editor/read";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  dragTo,
  fold,
  givesWay,
  NARROWEST,
  RAIL,
  sideWidth,
  unwiden,
  useBreadth,
  useRoomFor,
  WIDE_WINDOW,
  WIDEST,
} from "../breadth";
import type { Filed } from "../core";
import { DOC_ASIDE_FROM, DOC_FROM } from "../layout";
import { t } from "../locales";
import { DOC } from "../markdown";
import Docs from "../ui/Docs";
import { counted } from "../ui/paperFacts";

const store = vi.hoisted(() => ({
  ran: [] as string[],
  went: [] as string[],
  author: null as string | null,
  editor: null as string | null,
  born: null as string | null,
  edited: undefined as unknown,
  sent: [] as string[],
  stamped: [] as boolean[],
  body: null as string | null,
  written: [] as string[],
}));

vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string, args?: { body?: string }) => {
    store.sent.push(cmd);
    if (cmd === "doc_write") store.written.push(String(args?.body));
    switch (cmd) {
      case "doc_read":
        return Promise.resolve(store.body ?? "# Compras\n\nleche");
      case "doc_facts":
        return Promise.resolve({
          made: 1772668800,
          wrote: 1772755200,
          bytes: 8400,
          author: store.author,
          editor: store.editor,
          born: store.born,
          edited: store.edited,
        });
      default:
        return Promise.resolve(null);
    }
  }),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  save: () => Promise.resolve("D:/salida/Compras.pdf"),
  open: () => Promise.resolve(null),
  ask: () => Promise.resolve(true),
}));

vi.mock("../ui/printing", () => ({
  pdfOf: async () => ({
    blob: new Blob(["%PDF"], { type: "application/pdf" }),
    notDrawn: 0,
  }),
  STAMPING: { covered: false, credited: false },
  stampOf: (_: string, __: string, chosen: { covered: boolean; credited: boolean }) => {
    store.stamped.push(chosen.credited);
    return Promise.resolve({ credited: chosen.credited });
  },
  factsCard: () => Promise.resolve(undefined),
  seenIn: () => ({ turns: [], opened: [] }),
  seenNow: () => Promise.resolve({ turns: [], opened: [] }),
}));

vi.mock("../ui/Sheet", () => ({
  default: ({
    value,
    onWrite,
    onBlocks,
    onOutline,
    onReady,
  }: {
    value: string;
    onWrite: (text: string) => void;
    onBlocks?: (blocks: unknown[]) => void;
    onOutline?: (heads: unknown[]) => void;
    onReady?: (read: () => unknown) => void;
  }) => {
    useEffect(() => {
      onBlocks?.([
        { key: "h1", label: "Title", hint: "#", icon: "A", run: () => store.ran.push("h1") },
        {
          key: "code",
          label: "Code block",
          hint: "```",
          icon: "C",
          run: () => store.ran.push("code"),
        },
        {
          key: "link",
          label: "Link",
          hint: "[ ]( )",
          icon: "L",
          run: () => store.ran.push("link"),
        },
      ]);
      onOutline?.([
        { key: "1", level: 1, text: "Compras", go: () => store.went.push("Compras") },
        { key: "2", level: 2, text: "Fruta", go: () => store.went.push("Fruta") },
      ]);
      onReady?.(() => ({ type: "doc", content: [] }));
    }, [onBlocks, onOutline, onReady]);
    return <textarea aria-label="editor" value={value} onChange={(e) => onWrite(e.target.value)} />;
  },
}));

const known: Filed[] = [
  { id: "01F", file: "a3f1-0001", title: "Compras", folder: null, archived: false, away: false },
];

const widen = (px: number) => {
  Object.defineProperty(window, "innerWidth", { value: px, configurable: true, writable: true });
};

const resize = (px: number) => {
  act(() => {
    widen(px);
    window.dispatchEvent(new Event("resize"));
  });
};

const show = (open = "a3f1-0001") =>
  render(<Docs open={open} known={known} onKept={vi.fn()} onError={vi.fn()} />);

const showBare = () => render(<Docs known={known} onKept={vi.fn()} onError={vi.fn()} />);

const column = () => screen.queryByRole("complementary", { name: "About this document" });

const pick = async (paper: string) => {
  const choice = await waitFor(() => {
    const found = document.querySelector<HTMLElement>("[data-sheet-choice]");
    expect(found).not.toBeNull();
    return found as HTMLElement;
  });
  await userEvent.click(within(choice).getByRole("button", { name: paper }));
};

describe("the column beside a document", () => {
  beforeEach(() => {
    store.ran = [];
    store.went = [];
    store.author = null;
    store.editor = null;
    store.born = null;
    store.edited = undefined;
    store.sent = [];
    store.body = null;
    store.written = [];
    widen(1700);
  });

  it("says nothing about who wrote it while nobody has signed this store", async () => {
    show();

    const aside = await screen.findByRole("complementary", { name: "About this document" });
    await within(aside).findByText("8.4 kB");
    expect(within(aside).queryByText("Author")).toBeNull();
    expect(within(aside).queryByText("Edited by")).toBeNull();
  });

  it("names the author, and names the editor only when somebody else wrote it", async () => {
    store.author = "fulanito";
    store.editor = "rgdevment";
    show();

    const aside = await screen.findByRole("complementary", { name: "About this document" });
    await within(aside).findByText("Author");
    expect(within(aside).getByText("fulanito")).toBeTruthy();
    expect(within(aside).getByText("Edited by")).toBeTruthy();
    expect(within(aside).getByText("rgdevment")).toBeTruthy();
  });

  it("lists who edited it as the parcel's signer tells it, each beside a fingerprint", async () => {
    store.edited = {
      by: { name: "ana", checked: false, print: "11111 22222 33333 44444" },
      editors: [{ name: "beto", checked: false, print: "55555 66666 77777 88888" }],
    };
    show();

    const aside = await screen.findByRole("complementary", { name: "About this document" });
    expect(
      await within(aside).findByText(
        "Who edited it, as ana tells it · fingerprint 11111 22222 33333 44444",
      ),
    ).toBeTruthy();
    expect(within(aside).getByText("beto")).toBeTruthy();
    expect(within(aside).getByText("55555 66666 77777 88888")).toBeTruthy();
  });

  it("shows itself the first time the window is wide enough", async () => {
    show();

    expect(await screen.findByRole("complementary", { name: "About this document" })).toBeTruthy();
  });

  it("stays away on a narrow window while nobody has asked for it", async () => {
    widen(1100);
    show();

    await screen.findByLabelText("editor");
    expect(column()).toBeNull();
  });

  it("shows itself by default right at the 1576 threshold", async () => {
    widen(1576);
    show();

    expect(await screen.findByRole("complementary", { name: "About this document" })).toBeTruthy();
  });

  it("stays away by default a pixel short of the room it needs beside the sidebar", async () => {
    widen(1575);
    show();

    await screen.findByLabelText("editor");
    expect(column()).toBeNull();
  });

  it("shows itself on a smaller window once the sidebar is folded to its icons", async () => {
    act(() => fold(true));
    widen(DOC_ASIDE_FROM + RAIL + 8);
    show();

    expect(await screen.findByRole("complementary", { name: "About this document" })).toBeTruthy();
    act(() => unwiden());
  });

  it("stays closed while the window stays the size it was", async () => {
    show();
    await userEvent.click(await screen.findByRole("button", { name: t("asideHide") }));

    resize(1720);
    expect(column()).toBeNull();
  });

  it("retires when the window is no longer wide enough", async () => {
    show();
    await screen.findByRole("complementary", { name: "About this document" });

    resize(1100);
    expect(column()).toBeNull();
  });

  it("stays closed when the window grows again once it was closed by hand", async () => {
    show();
    await userEvent.click(await screen.findByRole("button", { name: t("asideHide") }));
    expect(column()).toBeNull();

    resize(1100);
    resize(1700);

    expect(column()).toBeNull();
    expect(screen.getByRole("button", { name: t("asideShow") })).toBeTruthy();
  });

  it("comes back by itself when the window grows again after it hid by itself", async () => {
    show();
    await screen.findByRole("complementary", { name: "About this document" });

    resize(1100);
    expect(column()).toBeNull();
    resize(1700);

    expect(await screen.findByRole("complementary", { name: "About this document" })).toBeTruthy();
  });

  it("holds a column asked for on a narrow window", async () => {
    widen(1100);
    show();
    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));

    expect(await screen.findByRole("complementary", { name: "About this document" })).toBeTruthy();
  });

  it("stays shut beside sheets it would cover, and asks the room it needs when asked for", async () => {
    store.body = SHEETS;
    widen(1366);
    const asked = vi.fn();
    render(
      <Docs open="a3f1-0001" known={known} onKept={vi.fn()} onError={vi.fn()} onRoom={asked} />,
    );
    await screen.findByLabelText("editor");
    expect(column()).toBeNull();
    await waitFor(() => expect(asked).toHaveBeenLastCalledWith(928));

    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));
    expect(await screen.findByRole("complementary", { name: "About this document" })).toBeTruthy();
    await waitFor(() => expect(asked).toHaveBeenLastCalledWith(928 + 324));
    act(() => unwiden());
  });

  it("stays shut by default beside sheets where the column alone would fit", async () => {
    store.body = "---\nsheets: on\n---\n# Compras\n\nleche";
    act(() => fold(true));
    widen(1200);
    show();
    await screen.findByLabelText("editor");

    expect(column()).toBeNull();
    act(() => unwiden());
  });

  it("opens over the sheets only on a window where no folding makes room", async () => {
    store.body = "---\nsheets: on\n---\n# Compras\n\nleche";
    widen(1200);
    show();
    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));

    expect(await screen.findByRole("complementary", { name: "About this document" })).toBeTruthy();
  });

  it("stays up when sheets are switched on from it, folding the sidebar for their room", async () => {
    show();
    const column = await screen.findByRole("complementary", { name: "About this document" });
    // The panels are drawn into the column just after it mounts, so the paper is waited for.
    await userEvent.click(within(column).getByRole("tab", { name: t("designIs") }));
    await pick(t("leafA4"));

    await waitFor(() => expect(store.sent).toContain("doc_write"));
    expect(await screen.findByRole("complementary", { name: "About this document" })).toBeTruthy();
    act(() => unwiden());
  });

  it("stays up when sheets are switched on from a column asked for on a narrow window", async () => {
    widen(1200);
    show();
    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));
    const column = await screen.findByRole("complementary", { name: "About this document" });
    // The panels are drawn into the column just after it mounts, so the paper is waited for.
    await userEvent.click(within(column).getByRole("tab", { name: t("designIs") }));
    await pick(t("leafA4"));

    await waitFor(() => expect(store.sent).toContain("doc_write"));
    expect(await screen.findByRole("complementary", { name: "About this document" })).toBeTruthy();
  });

  it("is read after its button and before the page, which keeps Tab to itself", async () => {
    show();
    const aside = await screen.findByRole("complementary", { name: "About this document" });
    const turn = document.querySelector("[data-side-turn]") as Element;
    const page = await screen.findByLabelText("editor");

    expect(turn.compareDocumentPosition(aside)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    expect(aside.compareDocumentPosition(page)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
  });

  it("turns the sheets on when a paper is picked on a document without them", async () => {
    show();
    const aside = await screen.findByRole("complementary", { name: "About this document" });
    await userEvent.click(within(aside).getByRole("tab", { name: t("designIs") }));

    await pick(t("leafLetter"));

    await waitFor(() => expect(store.written).not.toEqual([]));
    const [front, text] = store.written[store.written.length - 1].split("\n---\n");
    expect(front.split("\n").sort()).toEqual(["---", "paper: letter", "sheets: on"]);
    expect(text).toContain("# Compras\n\nleche");
    act(() => unwiden());
  });

  it("turns its one button into the way to hide the column while it is up", async () => {
    show();
    await screen.findByRole("complementary", { name: "About this document" });

    expect(screen.queryByRole("button", { name: t("asideShow") })).toBeNull();
    expect(screen.getByRole("button", { name: t("asideHide") })).toBeTruthy();
    expect(document.querySelectorAll("[data-side-turn]")).toHaveLength(1);
    expect(screen.queryByRole("button", { name: t("besideShut") })).toBeNull();
  });

  it("offers neither column nor handle when no document is open", async () => {
    showBare();

    expect(await screen.findByText("Pick a document, or make one")).toBeTruthy();
    expect(column()).toBeNull();
    expect(document.querySelector("[data-side-turn]")).toBeNull();
  });
});

describe("what the column carries", () => {
  beforeEach(() => {
    store.ran = [];
    store.went = [];
    widen(1700);
  });

  it("counts the words of the document, not its markup", async () => {
    show();
    await screen.findByRole("complementary", { name: "About this document" });

    expect(await screen.findByText("2 words")).toBeTruthy();
  });

  it("says what the file takes up on disk", async () => {
    show();

    expect(await screen.findByText("8.4 kB")).toBeTruthy();
  });

  it("jumps to a heading from the outline", async () => {
    show();
    await userEvent.click(await screen.findByRole("button", { name: "Fruta" }));

    expect(store.went).toEqual(["Fruta"]);
  });
});

describe("where the document rests", () => {
  const sheetOf = () => screen.getByLabelText("editor").closest("div");
  const roomOf = () => sheetOf()?.parentElement;

  it("stays centred, always", async () => {
    widen(1700);
    show();
    await screen.findByRole("complementary", { name: "About this document" });

    expect(sheetOf()?.className).toContain("mx-auto");
  });

  it("gives the column its room when what is left still fits the page", async () => {
    widen(1700);
    show();
    await screen.findByRole("complementary", { name: "About this document" });

    expect(roomOf()?.style.paddingRight).toBe("324px");
  });

  it("makes room for the column where the page has to narrow beside it", async () => {
    widen(1700);
    show();
    await screen.findByRole("complementary", { name: "About this document" });

    expect(roomOf()?.style.paddingRight).toBe("324px");
  });

  it("moves the text aside for a column asked for on a narrow window, never lying over it", async () => {
    act(() => fold(true));
    widen(1100);
    show();
    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));
    await screen.findByRole("complementary", { name: "About this document" });

    expect(roomOf()?.style.paddingRight).toBe("324px");
    act(() => unwiden());
  });

  it("lets the column lie over a page it would squeeze past reading", async () => {
    widen(900);
    show();
    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));
    await screen.findByRole("complementary", { name: "About this document" });

    expect(roomOf()?.style.paddingRight).toBe("0px");
    expect(column()?.hasAttribute("data-over")).toBe(true);
  });

  it("reserves nothing while the column is away", async () => {
    widen(1700);
    show();
    await userEvent.click(await screen.findByRole("button", { name: t("asideHide") }));

    expect(roomOf()?.style.paddingRight).toBe("0px");
  });

  it("is never narrowed, whatever the window", async () => {
    widen(1100);
    show();
    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));

    expect(sheetOf()?.style.maxWidth).toBe("");
  });
});

describe("measuring a document", () => {
  it("does not count the markup as words", () => {
    expect(worded("# Compras\n\n- leche\n- pan")).toBe(3);
  });

  it("leaves fenced code out of the count", () => {
    expect(worded("hola\n\n```\nlet x = 1\n```\n\nadios")).toBe(2);
  });

  it("counts the documents the text points at", () => {
    expect(counted(`[a](${DOC}01) y [b](${DOC}02)`, DOC)).toBe(2);
  });
});

describe("what the column offers for the document", () => {
  beforeEach(() => {
    URL.createObjectURL = () => "blob:probe";
    URL.revokeObjectURL = () => {};
  });

  const ways = [
    "Preview the PDF",
    "Export to PDF…",
    "Export as HTML…",
    "Export as Word…",
    "Copy as Markdown",
    "Copy link",
    "Save a copy as Markdown…",
  ];

  const pick = async (way: string) => {
    await userEvent.click(await screen.findByRole("button", { name: /^export$/i }));
    await userEvent.click(await screen.findByRole("menuitem", { name: new RegExp(way) }));
  };

  it("gathers every way out under one button, in the order they are reached for", async () => {
    widen(1700);
    show();
    await screen.findByRole("complementary", { name: "About this document" });

    // The column draws its rows once the document's facts arrive, which a slow run reaches after the panel itself.
    await userEvent.click(await screen.findByRole("button", { name: /^export$/i }));

    const said = screen.getAllByRole("menuitem").map((one) => one.textContent ?? "");
    expect(ways.map((way) => said.findIndex((one) => one.includes(way)))).toEqual([
      0, 1, 2, 3, 4, 5, 6,
    ]);
  });

  it("asks before a PDF leaves whether it carries the credit, unticked unless the person ticks it", async () => {
    store.author = "rgdevment";
    widen(1700);
    show();
    await screen.findByRole("complementary", { name: "About this document" });

    await pick("Export to PDF");

    const box = await screen.findByText("A quiet “Made with Tisty” at the end");
    const tick = within(box.closest("label") as HTMLElement).getByRole("checkbox");
    expect((tick as HTMLInputElement).checked).toBe(false);
    await userEvent.click(tick);
    expect((tick as HTMLInputElement).checked).toBe(true);
    await userEvent.click(screen.getByRole("button", { name: /^export pdf$/i }));

    await waitFor(() => expect(store.sent).toContain("keep_file"));
    expect(store.stamped[store.stamped.length - 1]).toBe(true);
  });

  it("names each way by what it makes, so no verb has to mean two things", async () => {
    widen(1700);
    show();
    await screen.findByRole("complementary", { name: "About this document" });

    await userEvent.click(await screen.findByRole("button", { name: /^export$/i }));

    expect(screen.getByRole("menuitem", { name: /Export to PDF/ })).toBeTruthy();
    expect(screen.getByRole("menuitem", { name: /Save a copy as Markdown/ })).toBeTruthy();
  });

  it("says it goes back to the document, never a Close beside the window's own", async () => {
    widen(1700);
    show();
    await pick("Preview the PDF");

    expect(await screen.findByRole("button", { name: "← Back to the document" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Close" })).toBeNull();
  });

  it("previews with the same choices the export offers, and redraws as they change", async () => {
    store.stamped = [];
    widen(1700);
    show();
    await pick("Preview the PDF");
    const credit = await screen.findByRole("checkbox", {
      name: "A quiet “Made with Tisty” at the end",
    });
    await waitFor(() => expect(store.stamped).toEqual([false]));

    await userEvent.click(credit);

    await waitFor(() => expect(store.stamped[store.stamped.length - 1]).toBe(true));
    expect((credit as HTMLInputElement).checked).toBe(true);
  });

  it("lets the preview go when the section is left, instead of leaking it", async () => {
    const freed: string[] = [];
    URL.revokeObjectURL = (one: string) => {
      freed.push(one);
    };
    widen(1700);
    const view = show();
    await pick("Preview the PDF");
    expect(await screen.findByRole("button", { name: "← Back to the document" })).toBeTruthy();

    view.unmount();

    expect(freed).toContain("blob:probe");
  });

  it("shuts the preview when told to", async () => {
    widen(1700);
    show();
    await pick("Preview the PDF");
    await userEvent.click(await screen.findByRole("button", { name: "← Back to the document" }));

    expect(screen.queryByRole("button", { name: "← Back to the document" })).toBeNull();
  });

  it("says how often the writing leans on each tag it carries", async () => {
    render(
      <Docs
        open="a3f1-0001"
        known={[{ ...known[0], tags: ["legal"] }]}
        onKept={vi.fn()}
        onError={vi.fn()}
      />,
    );
    const editor = await screen.findByLabelText("editor");

    fireEvent.change(editor, { target: { value: "#legal arriba y otra vez #legal" } });

    const chip = await screen.findByTitle("2 times in this document");
    expect(chip.textContent).toBe("#legal2");
  });
});

const TABLOID = "---\nsheets: on\npaper: tabloid\n---\n# Compras\n\nleche";
const SHEETS = "---\nsheets: on\n---\n# Compras\n\nleche";

const kept = vi.fn();
const failed = vi.fn();

function Beside() {
  const [need, setNeed] = useState(DOC_ASIDE_FROM);
  useRoomFor(need);
  const breadth = useBreadth();
  return (
    <>
      <output aria-label="sidebar">{sideWidth(breadth, window.innerWidth >= WIDE_WINDOW)}</output>
      <Docs open="a3f1-0001" known={known} onKept={kept} onError={failed} onRoom={setNeed} />
    </>
  );
}

function Quiet() {
  useRoomFor(0);
  return null;
}

describe("the panel gives way before the sidebar does", () => {
  const side = () => Number(screen.getByLabelText("sidebar").textContent);
  const ready = async () => {
    render(<Beside />);
    await screen.findByLabelText("editor");
  };
  const panel = () => screen.findByRole("complementary", { name: "About this document" });

  beforeEach(() => {
    store.body = null;
    store.sent = [];
    act(() => unwiden());
  });

  afterEach(() => {
    act(() => unwiden());
    render(<Quiet />);
  });

  it("shows the panel from 1576 with the sidebar of 316 untouched", async () => {
    widen(1576);
    await ready();
    expect(await panel()).toBeTruthy();
    expect(side()).toBe(316);

    resize(1700);
    expect(column()).not.toBeNull();
    expect(side()).toBe(316);
  });

  it("hides the panel a pixel short of the room, keeping the sidebar open", async () => {
    widen(1575);
    await ready();

    expect(column()).toBeNull();
    expect(side()).toBe(316);
  });

  it("keeps the shipped sidebar of 304 open below 1440, with the panel hidden", async () => {
    widen(1439);
    await ready();

    expect(column()).toBeNull();
    expect(side()).toBe(304);
  });

  it("folds the shipped sidebar only under 1240, where the text would get less than 928", async () => {
    widen(1700);
    await ready();

    for (const across of [1575, 1440, 1439, 1300, 1240]) {
      resize(across);
      expect(column()).toBeNull();
      expect(side()).toBeGreaterThan(RAIL);
    }
    resize(1239);
    expect(side()).toBe(RAIL);
    resize(1200);
    expect(side()).toBe(RAIL);
    expect(1200 - RAIL - 8).toBeGreaterThanOrEqual(DOC_FROM);
  });

  it("hides the panel under 1740 with a sidebar of 480, and keeps the sidebar", async () => {
    act(() => dragTo(WIDEST));
    widen(1740);
    await ready();
    expect(await panel()).toBeTruthy();
    expect(side()).toBe(WIDEST);

    resize(1739);
    expect(column()).toBeNull();
    expect(side()).toBe(WIDEST);
  });

  it("folds a sidebar of 480 only under 1416", async () => {
    act(() => dragTo(WIDEST));
    widen(1416);
    await ready();
    expect(side()).toBe(WIDEST);

    resize(1415);
    expect(side()).toBe(RAIL);
    expect(column()).toBeNull();
  });

  it("hides the panel under 1612 with a sidebar of 352, and folds it under 1288", async () => {
    act(() => dragTo(352));
    widen(1612);
    await ready();
    expect(await panel()).toBeTruthy();
    expect(side()).toBe(352);

    resize(1611);
    expect(column()).toBeNull();
    expect(side()).toBe(352);

    resize(1288);
    expect(side()).toBe(352);
    resize(1287);
    expect(side()).toBe(RAIL);
  });

  it("hides the panel under 1554 with the narrowest sidebar, and folds it under 1230", async () => {
    act(() => dragTo(NARROWEST));
    widen(1554);
    await ready();
    expect(await panel()).toBeTruthy();
    expect(side()).toBe(NARROWEST);

    resize(1553);
    expect(column()).toBeNull();
    expect(side()).toBe(NARROWEST);

    resize(1230);
    expect(side()).toBe(NARROWEST);
    resize(1229);
    expect(side()).toBe(RAIL);
  });

  it("goes from everything to the rail without ever crowding the text, sweeping 1780 down to 1200", async () => {
    act(() => dragTo(WIDEST));
    widen(1780);
    await ready();
    await panel();

    const seen: [number, boolean, number][] = [];
    for (let across = 1780; across >= 1200; across -= 10) {
      resize(across);
      seen.push([across, column() !== null, side()]);
    }

    for (const [across, beside, bar] of seen) {
      if (beside) expect(across - bar - 8).toBeGreaterThanOrEqual(DOC_ASIDE_FROM);
      else expect(across - bar - 8).toBeGreaterThanOrEqual(DOC_FROM);
    }
    expect(seen.find(([, beside]) => !beside)?.[0]).toBe(1730);
    expect(seen.find(([, , bar]) => bar === RAIL)?.[0]).toBe(1410);
    expect(seen[seen.length - 1]).toEqual([1200, false, RAIL]);
  });

  it("draws the same layout at every width, whichever way the window arrived", async () => {
    act(() => dragTo(WIDEST));
    widen(1780);
    await ready();
    await panel();
    const down = new Map<number, [boolean, number]>();
    for (let across = 1780; across >= 1200; across -= 20) {
      resize(across);
      down.set(across, [column() !== null, side()]);
    }

    for (let across = 1200; across <= 1780; across += 20) {
      resize(across);
      expect([column() !== null, side()]).toEqual(down.get(across));
    }
    expect(column()).not.toBeNull();
    expect(side()).toBe(WIDEST);
  });

  it("ends a sweep from 1780 to 1200 and back with everything visible again", async () => {
    act(() => dragTo(WIDEST));
    widen(1780);
    await ready();
    await panel();

    resize(1200);
    resize(1780);

    expect(await panel()).toBeTruthy();
    expect(side()).toBe(WIDEST);
  });

  it("counts a sidebar folded by hand as the rail, so the panel shows from the rail's room", async () => {
    act(() => fold(true));
    widen(DOC_ASIDE_FROM + RAIL + 8);
    await ready();

    expect(await panel()).toBeTruthy();
    expect(side()).toBe(RAIL);

    resize(DOC_ASIDE_FROM + RAIL + 8 - 1);
    expect(column()).toBeNull();
    expect(side()).toBe(RAIL);
  });

  it("keeps the panel at a width where a sidebar left open would hide it, once folded by hand", async () => {
    act(() => fold(true));
    widen(1400);
    await ready();

    expect(await panel()).toBeTruthy();
    expect(side()).toBe(RAIL);
  });

  it("hides the panel before folding the sidebar when the window shrinks again after asking for it", async () => {
    widen(1400);
    await ready();
    expect(column()).toBeNull();
    expect(side()).toBe(304);

    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));
    expect(await panel()).toBeTruthy();
    expect(side()).toBe(RAIL);

    resize(1700);
    expect(column()).not.toBeNull();
    expect(side()).toBe(316);

    resize(1400);
    expect(column()).toBeNull();
    expect(side()).toBe(304);
  });

  it("folds the sidebar for A4 sheets when the panel is asked for beside them", async () => {
    store.body = SHEETS;
    widen(1400);
    await ready();
    expect(column()).toBeNull();
    expect(side()).toBe(304);

    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));
    expect(await panel()).toBeTruthy();
    expect(side()).toBe(RAIL);
  });

  it("asks A4 sheets no more room than a column, since the text already needs 928", async () => {
    store.body = SHEETS;
    widen(1576);
    await ready();
    expect(await panel()).toBeTruthy();
    expect(side()).toBe(316);

    resize(1575);
    expect(column()).toBeNull();
    expect(side()).toBe(316);
  });

  it("asks a wider paper its own width and margins, hiding the panel before folding the sidebar", async () => {
    store.body = TABLOID;
    widen(1752);
    await ready();
    expect(await panel()).toBeTruthy();
    expect(side()).toBe(316);

    resize(1751);
    expect(column()).toBeNull();
    expect(side()).toBe(316);

    resize(1416);
    expect(side()).toBe(316);
    resize(1415);
    expect(side()).toBe(RAIL);
  });

  it("keeps the panel up when sheets are switched on from it, without folding the sidebar by hand", async () => {
    widen(1700);
    await ready();
    const aside = await panel();

    await userEvent.click(within(aside).getByRole("tab", { name: t("designIs") }));
    await pick(t("leafA4"));

    await waitFor(() => expect(store.sent).toContain("doc_write"));
    expect(await panel()).toBeTruthy();
    expect(JSON.parse(localStorage.getItem("tisty.breadth") ?? "{}").folded ?? false).toBe(false);
  });
});

describe("what a document tells the window it needs", () => {
  const mount = (onRoom: (need: number) => void, open?: string) =>
    render(<Docs open={open} known={known} onKept={kept} onError={failed} onRoom={onRoom} />);
  const last = (fn: ReturnType<typeof vi.fn>) => fn.mock.calls[fn.mock.calls.length - 1][0];

  beforeEach(() => {
    store.body = null;
    act(() => unwiden());
    widen(1700);
  });

  it("asks for the text and the panel while the panel is beside", async () => {
    const onRoom = vi.fn();
    mount(onRoom, "a3f1-0001");
    await screen.findByRole("complementary", { name: "About this document" });

    await waitFor(() => expect(last(onRoom)).toBe(DOC_FROM + 324));
  });

  it("asks for the text alone when the panel hid by itself", async () => {
    widen(1100);
    const onRoom = vi.fn();
    mount(onRoom, "a3f1-0001");
    await screen.findByLabelText("editor");

    await waitFor(() => expect(last(onRoom)).toBe(DOC_FROM));
  });

  it("asks for the text alone once the panel is closed by hand", async () => {
    const onRoom = vi.fn();
    mount(onRoom, "a3f1-0001");
    await userEvent.click(await screen.findByRole("button", { name: t("asideHide") }));

    await waitFor(() => expect(last(onRoom)).toBe(DOC_FROM));
  });

  it("asks for the text again once the panel is hidden by hand and the window grows", async () => {
    const onRoom = vi.fn();
    mount(onRoom, "a3f1-0001");
    await userEvent.click(await screen.findByRole("button", { name: t("asideHide") }));
    resize(1900);

    await waitFor(() => expect(last(onRoom)).toBe(DOC_FROM));
    expect(column()).toBeNull();
  });

  it("asks for the paper and its margins when they are wider than the text, and what the rail leaves when the panel is forced beside", async () => {
    store.body = TABLOID;
    widen(1300);
    const onRoom = vi.fn();
    mount(onRoom, "a3f1-0001");
    await screen.findByLabelText("editor");
    await waitFor(() => expect(last(onRoom)).toBe(1056 + 48));

    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));

    await waitFor(() => expect(last(onRoom)).toBe(1300 - RAIL - 8));
  });

  it("asks what the rail leaves for a panel forced at 1300, which folds the shipped sidebar", async () => {
    widen(1300);
    const onRoom = vi.fn();
    mount(onRoom, "a3f1-0001");
    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));

    await waitFor(() => expect(last(onRoom)).toBe(1300 - RAIL - 8));
    expect(givesWay(1300, last(onRoom), null)).toBe(true);
  });

  it("asks the text and the panel for a panel forced at 1400, where the rail leaves enough", async () => {
    widen(1400);
    const onRoom = vi.fn();
    mount(onRoom, "a3f1-0001");
    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));

    await waitFor(() => expect(last(onRoom)).toBe(DOC_FROM + 324));
  });

  it("asks what the rail leaves for a panel forced at 1200", async () => {
    widen(1200);
    const onRoom = vi.fn();
    mount(onRoom, "a3f1-0001");
    await userEvent.click(await screen.findByRole("button", { name: t("asideShow") }));

    await waitFor(() => expect(last(onRoom)).toBe(1200 - RAIL - 8));
  });

  it("asks nothing with no document", async () => {
    const onRoom = vi.fn();
    mount(onRoom);
    await screen.findByText("Pick a document, or make one");

    await waitFor(() => expect(last(onRoom)).toBe(0));
  });
});
