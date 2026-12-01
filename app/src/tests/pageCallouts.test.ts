import { afterEach, describe, expect, it, vi } from "vitest";
import { calloutChipped, calloutIn } from "../ui/pageCallouts";

let stopped: (() => void) | null = null;

afterEach(() => {
  stopped?.();
  stopped = null;
  document.body.innerHTML = "";
});

const PAGE =
  '<article class="page">' +
  '<p id="plain">Intro</p>' +
  '<blockquote id="note" data-callout="note"><p id="inner">Hola</p></blockquote>' +
  '<blockquote id="idea" data-callout="idea"><p>Idea</p></blockquote>' +
  '<blockquote id="quote"><p>Cita</p></blockquote>' +
  "</article>";

const chipped = (asked = vi.fn()) => {
  document.body.innerHTML = PAGE;
  const made = calloutChipped(document, asked);
  stopped = made.stop;
  const chip = document.querySelector<HTMLButtonElement>(".page-callout") as HTMLButtonElement;
  return { chip, asked };
};

const over = (id: string) =>
  document.getElementById(id)?.dispatchEvent(new MouseEvent("mousemove", { bubbles: true }));

describe("the kind of a callout on the page", () => {
  it("reads the kind of a blockquote and nothing for an idea, a plain quote or other tags", () => {
    document.body.innerHTML = PAGE;
    expect(calloutIn(document.getElementById("note") as Element)).toBe("note");
    expect(calloutIn(document.getElementById("idea") as Element)).toBeNull();
    expect(calloutIn(document.getElementById("quote") as Element)).toBeNull();
    expect(calloutIn(document.getElementById("plain") as Element)).toBeNull();
  });
});

describe("the button beside a callout", () => {
  it("starts hidden and labelled", () => {
    const { chip } = chipped();
    expect(chip.hidden).toBe(true);
    expect(chip.getAttribute("aria-haspopup")).toBe("menu");
    expect(chip.getAttribute("aria-label")).toBeTruthy();
  });

  it("shows when the pointer moves over a callout, also over what is inside it", () => {
    const { chip } = chipped();
    over("note");
    expect(chip.hidden).toBe(false);
    over("plain");
    expect(chip.hidden).toBe(true);
    over("inner");
    expect(chip.hidden).toBe(false);
  });

  it("hides when the pointer moves out of the callout or leaves the page", () => {
    const { chip } = chipped();
    over("note");
    over("quote");
    expect(chip.hidden).toBe(true);
    over("note");
    expect(chip.hidden).toBe(false);
    document.documentElement.dispatchEvent(new MouseEvent("mouseleave"));
    expect(chip.hidden).toBe(true);
  });

  it("stays hidden over an idea and over a plain quote", () => {
    const { chip } = chipped();
    over("idea");
    expect(chip.hidden).toBe(true);
    over("quote");
    expect(chip.hidden).toBe(true);
  });

  it("stays while the pointer is on the button itself", () => {
    const { chip } = chipped();
    over("note");
    chip.dispatchEvent(new MouseEvent("mousemove", { bubbles: true }));
    expect(chip.hidden).toBe(false);
  });

  it("asks with the callout and a place under the button when it is pressed", () => {
    const { chip, asked } = chipped();
    over("note");
    vi.spyOn(chip, "getBoundingClientRect").mockReturnValue({
      left: 100,
      right: 120,
      top: 10,
      bottom: 30,
      width: 20,
      height: 20,
      x: 100,
      y: 10,
      toJSON: () => ({}),
    });
    chip.click();
    expect(asked).toHaveBeenCalledTimes(1);
    const [top, at] = asked.mock.calls[0];
    expect(top).toBe(document.getElementById("note"));
    expect(at).toMatchObject({ x: 100, y: 34, top: 10, right: 120 });
  });

  it("asks nothing when it is pressed with no callout shown", () => {
    const { chip, asked } = chipped();
    chip.click();
    expect(asked).not.toHaveBeenCalled();
  });

  it("places itself at the right of the callout, no further than the window", () => {
    const { chip } = chipped();
    const note = document.getElementById("note") as Element;
    vi.spyOn(note, "getBoundingClientRect").mockReturnValue({
      left: 10,
      right: 300,
      top: 40,
      bottom: 90,
      width: 290,
      height: 50,
      x: 10,
      y: 40,
      toJSON: () => ({}),
    });
    over("note");
    expect(chip.style.left).toBe("306px");
    expect(chip.style.top).toBe("46px");
  });

  it("follows the caret into a callout and leaves with it", () => {
    const { chip } = chipped();
    const text = document.getElementById("inner")?.firstChild as Node;
    document.getSelection()?.collapse(text, 1);
    document.dispatchEvent(new Event("selectionchange"));
    expect(chip.hidden).toBe(false);
    document.getSelection()?.collapse(document.getElementById("plain")?.firstChild as Node, 1);
    document.dispatchEvent(new Event("selectionchange"));
    expect(chip.hidden).toBe(true);
  });

  it("is removed when stopped", () => {
    const { chip } = chipped();
    stopped?.();
    stopped = null;
    expect(chip.isConnected).toBe(false);
  });
});
