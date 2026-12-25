import { afterEach, describe, expect, it } from "vitest";
import { addressOf, grounded, shownIn, wordsIn } from "../plugins/blockPicture";
import type { Picture } from "../plugins/pictures";

const svg = (inside = "", said = 'viewBox="0 0 40 20"') =>
  `<svg xmlns="http://www.w3.org/2000/svg" ${said}>${inside}</svg>`;
const picture = (more: Partial<Picture> = {}): Picture => ({
  svg: svg("<text>North</text><text> </text><text>South</text>"),
  title: "Chart",
  ...more,
});

const shown = () => {
  const one = shownIn(document, "Chart");
  document.body.append(one.host);
  return one;
};
const inside = (host: HTMLElement) => host.shadowRoot?.firstElementChild as HTMLElement;
const image = (host: HTMLElement) => host.shadowRoot?.querySelector("img") as HTMLImageElement;

afterEach(() => {
  document.body.innerHTML = "";
});

describe("where a block's picture lies", () => {
  it("is a group the keyboard reaches, named after the block", () => {
    const { host } = shown();
    expect(host.tabIndex).toBe(0);
    expect(host.getAttribute("role")).toBe("group");
    expect(host.getAttribute("aria-label")).toBe("Chart");
  });

  it("keeps its image in a shadow root, out of the page's pictures", async () => {
    const one = shown();
    await one.put(picture());
    expect(image(one.host).getAttribute("src")).toBe(addressOf(picture().svg));
    expect(image(one.host).draggable).toBe(false);
    expect(document.querySelectorAll("img")).toHaveLength(0);
  });

  it("says the words of the drawing in place of the image", async () => {
    const one = shown();
    await one.put(picture());
    expect(image(one.host).alt).toBe("North, South");
  });

  it("is as wide as its letters, past the page when it is not to be seen whole", async () => {
    const one = shown();
    await one.put(picture({ letters: 24 }));
    expect(image(one.host).style.width).toBe("24em");
    expect(image(one.host).style.maxWidth).toBe("none");
  });

  it.each([
    ["it says no letters", {}, "auto"],
    ["it is to be seen whole", { letters: 24, whole: true }, "24em"],
  ])("never passes the page's width when %s", async (_, more, width) => {
    const one = shown();
    await one.put(picture(more));
    expect(image(one.host).style.width).toBe(width);
    expect(image(one.host).style.maxWidth).toBe("100%");
  });

  it("leaves above it the room it asks for, and none unasked", async () => {
    const one = shown();
    await one.put(picture({ above: 36 }));
    expect(inside(one.host).style.paddingTop).toBe("36px");
    await one.put(picture());
    expect(inside(one.host).style.paddingTop).toBe("0px");
  });

  it("tells its figure how wide it is only while its drawing has a margin of its own", async () => {
    const figure = document.createElement("figure");
    const one = shown();
    figure.append(one.host);
    document.body.append(figure);
    const wide = () => figure.style.getPropertyValue("--drawing-wide");
    const margined = picture({ svg: svg("", 'data-margined=""'), letters: 24 });

    await one.put(margined);
    expect(wide()).toBe("24em");
    await one.put(picture({ letters: 24 }));
    expect(wide()).toBe("");
    await one.put(picture({ svg: margined.svg }));
    expect(wide()).toBe("");
    await one.put(margined);
    one.code("words");
    expect(wide()).toBe("");
  });

  it("shows the words of a block nothing drew, as text", () => {
    const one = shown();
    one.code("<b>a < b</b>");
    expect(inside(one.host).localName).toBe("pre");
    expect(inside(one.host).textContent).toBe("<b>a < b</b>");
  });

  it("does not lay an image that arrives after the words took its place", async () => {
    const one = shown();
    const late = one.put(picture());
    one.code("newer");
    await late;
    expect(inside(one.host).textContent).toBe("newer");
  });
});

describe("the words and the ground of a drawing", () => {
  it("reads a label once where the drawing gives it two ways", () => {
    const two = svg(
      '<switch><foreignObject><div xmlns="http://www.w3.org/1999/xhtml">Sur</div></foreignObject><text>Sur</text></switch>',
    );
    expect(wordsIn(addressOf(two))).toEqual(["Sur"]);
  });

  it("lays the sheet under the whole of the drawing", () => {
    const read = new DOMParser().parseFromString(
      grounded(svg("<circle r='1'/>", 'viewBox="-5 2 40 20"'), "#111"),
      "image/svg+xml",
    );
    const under = read.documentElement.firstElementChild as Element;
    expect(under.localName).toBe("rect");
    expect(["x", "y", "width", "height", "fill"].map((name) => under.getAttribute(name))).toEqual([
      "-5",
      "2",
      "40",
      "20",
      "#111",
    ]);
  });

  it("leaves the drawing as it is with no sheet colour or no box", () => {
    expect(grounded(svg(), "")).toBe(svg());
    expect(grounded(svg("", ""), "#111")).toBe(svg("", ""));
  });
});
