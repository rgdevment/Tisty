import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  drawn,
  each,
  icon,
  made,
  name,
  place,
  say,
} from "../../../create-tisty-plugin/template/sdk/draw";
import { modKey, onMac } from "../../../create-tisty-plugin/template/sdk/keys";

const into = () => document.body;
const parts = (names: string) =>
  [...names].map((name) => made("p", { id: name }, made("textarea", { value: name })));
const order = () => [...into().children].map((one) => one.id).join("");
const boxOf = (one: Element) => one.querySelector("textarea") as HTMLTextAreaElement;

const row = (id: string, says = id) => ({ id, says });

const orders = (names: string): string[] =>
  names === ""
    ? [""]
    : [...names].flatMap((one) => orders(names.replace(one, "")).map((rest) => one + rest));

beforeEach(() => document.body.replaceChildren());

describe("what a plugin draws with", () => {
  it("makes an element with its properties and what goes inside, words as words", () => {
    const press = vi.fn();
    const one = made("button", { type: "button", onclick: press, ariaPressed: "true" }, "<b>");
    one.click();
    expect(one.outerHTML).toBe('<button type="button" aria-pressed="true">&lt;b&gt;</button>');
    expect(press).toHaveBeenCalledOnce();
  });

  it("makes an icon from its lines and from any other piece, which nobody hears", () => {
    const one = icon("M20 6 9 17l-5-5", drawn("circle", { r: "1" }));
    expect(one.outerHTML).toBe(
      '<svg viewBox="0 0 24 24" aria-hidden="true" class="glyph"><path d="M20 6 9 17l-5-5"></path><circle r="1"></circle></svg>',
    );
  });

  it("names what shows no words, for the pointer and for who hears the page", () => {
    const one = made("button", { type: "button" }, icon("M0 0"));
    name(one, "Keep");
    name(one, "Guardar");
    expect([one.title, one.getAttribute("aria-label"), one.textContent]).toEqual([
      "Guardar",
      "Guardar",
      "",
    ]);
  });

  it("makes a picture by its attributes", () => {
    const one = drawn("svg", { viewBox: "0 0 24 24" }, drawn("path", { d: "M0 0" }));
    expect(one).toBeInstanceOf(SVGSVGElement);
    expect(one.outerHTML).toBe('<svg viewBox="0 0 24 24"><path d="M0 0"></path></svg>');
  });

  it("says words only where they are others", () => {
    const one = made("p", {}, "same");
    const words = one.firstChild;
    say(one, "same");
    expect(one.firstChild).toBe(words);
    say(one, "other");
    expect(one.textContent).toBe("other");
  });

  it("leaves what is wanted, in its order, whatever was there and whoever holds the focus", () => {
    for (const was of ["", "a", "abcd", "dcba"]) {
      for (const now of [...orders("abcd"), "bd", "xa", "ax", "x", ""]) {
        for (const held of ["", ...was]) {
          const all = new Map(parts("abcdx").map((one) => [one.id, one]));
          const of = (names: string) => [...names].map((name) => all.get(name) ?? null);
          into().replaceChildren(...of(was).filter((one) => one !== null));
          const box = held ? boxOf(all.get(held) as Element) : null;
          box?.focus();
          const left = vi.fn();
          box?.addEventListener("blur", left);
          place(into(), of(now));
          expect(order(), `${was} to ${now}, on ${held}`).toBe(now);
          if (!box || !now.includes(held)) continue;
          expect(document.activeElement, `${was} to ${now}, on ${held}`).toBe(box);
          expect(left).not.toHaveBeenCalled();
        }
      }
    }
  });

  it("takes one that holds the focus from where it was, and leaves the others there", () => {
    const [a, b, c] = parts("abc");
    const [from, to] = [made("div", {}, a, b), made("div", {}, c)];
    into().append(from, to);
    boxOf(a).focus();
    place(to, [a, c]);
    place(from, [b]);
    expect([from, to].map((one) => [...one.children].map(({ id }) => id).join(""))).toEqual([
      "b",
      "ac",
    ]);
    expect(document.activeElement).toBe(boxOf(a));
  });

  it("leaves no words of before beside what is wanted", () => {
    const panel = made("div", {}, "Loading");
    place(panel, parts("a"));
    expect(panel.textContent).toBe("");
    expect(panel.children).toHaveLength(1);
  });

  it("gives a list to choose from its value, and leaves out what is not said", () => {
    const one = made(
      "select",
      { value: "y", title: undefined },
      made("option", { value: "x" }, "x"),
      made("option", { value: "y" }, "y"),
    );
    expect(one.value).toBe("y");
    expect(made("input", { type: "range", value: "150", max: "200" }).value).toBe("150");
    expect(one.hasAttribute("title")).toBe(false);
  });

  it("touches nothing that is already in its place", async () => {
    const all = parts("abc");
    place(into(), all);
    const seen = vi.fn();
    const watch = new MutationObserver(seen);
    watch.observe(into(), { childList: true, subtree: true });
    place(into(), [all[0], null, all[1], all[2]]);
    await Promise.resolve();
    expect(seen).not.toHaveBeenCalled();
    watch.disconnect();
  });

  it("each keeps the row of what stays, tells it what it is now, and forgets the one that left", () => {
    const makes = vi.fn(({ id }: { id: string; says: string }) => {
      const line = made("li", { id });
      return (now: { says: string }, mark: string) => {
        say(line, now.says + mark);
        return line;
      };
    });
    const rows = each(({ id }: { id: string; says: string }) => id, makes);
    const [first, second] = rows([row("a"), row("b")], "!");
    const again = rows([row("b", "new"), row("a")], "?");
    expect(again).toEqual([second, first]);
    expect(again.map((line) => line.textContent)).toEqual(["new?", "a?"]);
    expect(makes).toHaveBeenCalledTimes(2);
    rows([], "");
    expect(rows([row("a")], "")[0]).not.toBe(first);
  });
});

describe("the keys of a shortcut", () => {
  const command = { metaKey: true, ctrlKey: false };
  const control = { metaKey: false, ctrlKey: true };
  const running = (userAgent: string) =>
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(userAgent);
  afterEach(() => vi.restoreAllMocks());

  it("goes with Command on a Mac", () => {
    running("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15");
    expect([onMac(), modKey(command), modKey(control)]).toEqual([true, true, false]);
  });

  it("goes with Ctrl anywhere else", () => {
    running("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Edg/143.0.0.0");
    expect([onMac(), modKey(command), modKey(control)]).toEqual([false, false, true]);
  });
});
