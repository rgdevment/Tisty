import { act, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { type Head, heads, type Panel } from "tisty-editor/read";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import StandingIndex from "../ui/StandingIndex";

const AT: Record<string, number> = { Uno: 0, Dos: 300, Tres: 600 };
const PAGE = `<article class="page"><div class="front"></div><h1 data-title></h1>
  <h1>Uno</h1><p>a</p><h2>Dos</h2><p>b</p><h2>Tres</h2></article>`;

let clock = 0;
let scrolled = 0;
let waiting: FrameRequestCallback[] = [];

const rect = (top: () => number) => () => ({ top: top() }) as DOMRect;

const drawn = () => {
  act(() => {
    for (const one of waiting.splice(0)) one(clock);
  });
};

const laidOut = (page: Document) => {
  page.body.innerHTML = PAGE;
  for (const one of page.querySelectorAll<HTMLElement>("h1, h2")) {
    one.getBoundingClientRect = rect(() => AT[one.textContent ?? ""] ?? -1000);
    one.scrollIntoView = vi.fn();
  }
  return page;
};

const onShow = () => {
  const sheet = document.createElement("div");
  sheet.className = "scroller gutter";
  const frame = document.createElement("iframe");
  sheet.append(frame);
  document.body.append(sheet);
  const page = laidOut(frame.contentDocument as Document);
  sheet.getBoundingClientRect = rect(() => 0);
  frame.getBoundingClientRect = rect(() => -scrolled);
  return { sheet, frame, page };
};

const scrollTo = (sheet: HTMLElement, top: number) => {
  scrolled = top;
  fireEvent.scroll(sheet);
  drawn();
};

const scrollInside = (page: Document, top: number) => {
  scrolled = top;
  page.dispatchEvent(new Event("scroll"));
};

const reloaded = (frame: HTMLIFrameElement) => {
  const next = laidOut(document.implementation.createHTMLDocument());
  Object.defineProperty(frame, "contentDocument", { configurable: true, get: () => next });
  fireEvent.load(frame);
  return next;
};

const panelsOf = (listed: readonly Head[]): Panel[] => [
  {
    kind: "index",
    heads: listed,
    book: {
      up: { title: "Guide", onPick: vi.fn() },
      said: "Pages",
      pages: [
        {
          key: "leaf",
          title: "Leaf",
          current: true,
          away: false,
          archived: false,
          flagged: false,
          onPick: vi.fn(),
        },
      ],
    },
  },
];

const index = (listed: readonly Head[]) => {
  const view = render(<StandingIndex heads={listed} panels={panelsOf(listed)} />);
  drawn();
  return view;
};

const marked = () =>
  [...document.querySelectorAll('[aria-current="location"]')].map((one) => one.textContent);

const row = (name: string) => screen.getByRole("button", { name });

beforeEach(() => {
  clock = 0;
  scrolled = 0;
  waiting = [];
  vi.stubGlobal("requestAnimationFrame", (one: FrameRequestCallback) => waiting.push(one));
  vi.stubGlobal("cancelAnimationFrame", () => {});
  vi.spyOn(performance, "now").mockImplementation(() => clock);
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  document.querySelector(".scroller.gutter")?.remove();
});

describe("the index beside a page", () => {
  it("marks only the heading being read, counting past the properties that open the page", () => {
    const { page } = onShow();
    const listed = heads(page);
    expect(listed[0].level).toBe(0);
    scrolled = 300;

    index(listed);

    expect(marked()).toEqual(["Dos"]);
  });

  it("moves the mark as the page is scrolled", () => {
    const { sheet, page } = onShow();
    index(heads(page));
    expect(marked()).toEqual(["Uno"]);

    scrollTo(sheet, 600);
    expect(marked()).toEqual(["Tres"]);

    scrollTo(sheet, 320);
    expect(marked()).toEqual(["Dos"]);
  });

  it("hears a page that scrolls inside its frame", () => {
    const { page } = onShow();
    index(heads(page));

    scrollInside(page, 600);
    drawn();

    expect(marked()).toEqual(["Tres"]);
  });

  it("follows the page a new load brings, and lets the old one go", () => {
    const { frame, page } = onShow();
    index(heads(page));
    const next = reloaded(frame);
    drawn();

    scrollInside(page, 600);
    expect(waiting).toHaveLength(0);

    scrollInside(next, 300);
    drawn();
    expect(marked()).toEqual(["Dos"]);
  });

  it("leaves nothing listening once it is gone", () => {
    const { sheet, frame, page } = onShow();
    const view = index(heads(page));
    view.unmount();

    scrollInside(page, 600);
    fireEvent.scroll(sheet);
    const next = reloaded(frame);
    scrollInside(next, 300);

    expect(waiting).toHaveLength(0);
  });

  it("keeps the mark when the index is drawn again", () => {
    const { page } = onShow();
    const listed = heads(page);
    scrolled = 300;
    const view = index(listed);
    const before = row("Dos");

    view.rerender(<StandingIndex heads={listed} panels={panelsOf(listed)} />);

    expect(before.isConnected).toBe(false);
    expect(marked()).toEqual(["Dos"]);
  });

  it("marks a picked heading at once and holds it for a second against the scroll", () => {
    const { sheet, page } = onShow();
    index(heads(page));

    fireEvent.click(row("Tres"));
    expect(marked()).toEqual(["Tres"]);

    clock = 900;
    scrollTo(sheet, 300);
    expect(marked()).toEqual(["Tres"]);

    clock = 1100;
    scrollTo(sheet, 300);
    expect(marked()).toEqual(["Dos"]);
  });

  it("marks a heading picked with the keyboard", async () => {
    const { page } = onShow();
    index(heads(page));

    row("Tres").focus();
    await userEvent.keyboard("{Enter}");
    expect(marked()).toEqual(["Tres"]);

    row("Dos").focus();
    await userEvent.keyboard(" ");
    expect(marked()).toEqual(["Dos"]);
  });

  it("never marks a link to another page", () => {
    const { page } = onShow();
    index(heads(page));

    fireEvent.click(row("Leaf"));
    fireEvent.click(row("Guide"));

    expect(marked()).toEqual(["Uno"]);
    expect(row("Leaf").getAttribute("aria-current")).toBe("true");
    expect(row("Guide").hasAttribute("aria-current")).toBe(false);
  });

  it("marks nothing while no page is on show", () => {
    const { sheet, page } = onShow();
    const listed = heads(page);
    sheet.remove();

    index(listed);

    expect(row("Uno")).toBeTruthy();
    expect(marked()).toEqual([]);
  });
});

const Box = ({ children }: { children: ReactNode }) => <div className="scroller">{children}</div>;

describe("the panel that holds the index", () => {
  let rows: Record<string, number> = {};
  let tall = 20;
  let nav = { top: 0, height: 400 };

  const inBox = (offsets: Record<string, number>) => {
    rows = offsets;
    const { sheet, page } = onShow();
    const listed = heads(page);
    const view = render(<StandingIndex heads={listed} panels={panelsOf(listed)} />, {
      wrapper: Box,
    });
    const box = view.container.querySelector(".scroller") as HTMLElement;
    for (const one of [box, sheet, document.documentElement])
      Object.defineProperty(one, "scrollTop", { configurable: true, value: 0, writable: true });
    drawn();
    const outside = document.createElement("input");
    view.container.append(outside);
    outside.focus();
    const redraw = () => view.rerender(<StandingIndex heads={listed} panels={panelsOf(listed)} />);
    const untouched = () => {
      expect(document.activeElement).toBe(outside);
      expect(sheet.scrollTop).toBe(0);
      expect(document.documentElement.scrollTop).toBe(0);
    };
    return { sheet, box, redraw, untouched };
  };

  beforeEach(() => {
    tall = 20;
    nav = { top: 0, height: 400 };
    vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (
      this: Element,
    ) {
      if (this.matches(".scroller")) return { top: 100, bottom: 200, height: 100 } as DOMRect;
      const rolled = this.closest(".scroller")?.scrollTop ?? 0;
      const whole = this.matches(".side-index");
      const top = 100 + (whole ? nav.top : (rows[this.textContent ?? ""] ?? 0)) - rolled;
      const height = whole ? nav.height : tall;
      return { top, bottom: top + height, height } as DOMRect;
    });
  });

  afterEach(() => {
    Reflect.deleteProperty(document.documentElement, "scrollTop");
  });

  it("rolls just enough to bring the heading being read into sight, down and back up", () => {
    const { sheet, box, untouched } = inBox({ Uno: 20, Dos: 150, Tres: 300 });
    expect(box.scrollTop).toBe(0);

    scrollTo(sheet, 600);
    expect(box.scrollTop).toBe(228);

    scrollTo(sheet, 0);
    expect(box.scrollTop).toBe(12);
    untouched();
  });

  it("stays put for a heading already in sight", () => {
    const { sheet, box, untouched } = inBox({ Uno: 20, Dos: 50, Tres: 300 });
    box.scrollTop = 10;

    scrollTo(sheet, 300);

    expect(marked()).toEqual(["Dos"]);
    expect(box.scrollTop).toBe(10);
    untouched();
  });

  it("leaves it where it was rolled by hand while the same heading is read", () => {
    const { sheet, box, redraw, untouched } = inBox({ Uno: 20, Dos: 150, Tres: 300 });
    scrollTo(sheet, 600);
    box.scrollTop = 0;

    fireEvent.scroll(box);
    drawn();
    expect(box.scrollTop).toBe(0);

    redraw();
    expect(marked()).toEqual(["Tres"]);
    expect(box.scrollTop).toBe(0);
    untouched();
  });

  it("rolls nothing for a row with no height, as under a hidden tab", () => {
    const { sheet, box, untouched } = inBox({ Uno: 20, Dos: 150, Tres: 300 });
    tall = 0;

    scrollTo(sheet, 600);

    expect(marked()).toEqual(["Tres"]);
    expect(box.scrollTop).toBe(0);
    untouched();
  });

  it("is left alone while the pointer is over it", () => {
    const { sheet, box, untouched } = inBox({ Uno: 20, Dos: 150, Tres: 300 });
    const matches = box.matches.bind(box);
    const hover = vi
      .spyOn(box, "matches")
      .mockImplementation((asked) => asked === ":hover" || matches(asked));

    scrollTo(sheet, 600);
    expect(marked()).toEqual(["Tres"]);
    expect(box.scrollTop).toBe(0);

    hover.mockRestore();
    scrollTo(sheet, 300);
    expect(box.scrollTop).toBe(78);
    untouched();
  });

  it("is left alone while the keyboard is in it", async () => {
    const { sheet, box, untouched } = inBox({ Uno: 20, Dos: 150, Tres: 300 });
    await userEvent.tab({ shift: true });
    const held = document.activeElement as HTMLElement;
    expect(box.contains(held)).toBe(true);
    expect(box.querySelector(":focus-visible")).toBe(held);

    scrollTo(sheet, 600);
    expect(marked()).toEqual(["Tres"]);
    expect(box.scrollTop).toBe(0);
    expect(document.activeElement).toBe(held);

    await userEvent.tab();
    scrollTo(sheet, 300);
    expect(box.scrollTop).toBe(78);
    untouched();
  });

  it.each([
    ["above", { top: 0, height: 400 }, 1000],
    ["below", { top: 500, height: 400 }, 0],
  ])("is not pulled back when the whole index is %s what it shows", (_, where, rolled) => {
    const { sheet, box, untouched } = inBox({ Uno: 20, Dos: 150, Tres: 300 });
    nav = where;
    box.scrollTop = rolled;

    scrollTo(sheet, 600);

    expect(marked()).toEqual(["Tres"]);
    expect(box.scrollTop).toBe(rolled);
    untouched();
  });
});
