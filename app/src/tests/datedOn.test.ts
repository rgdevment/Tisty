import { describe, expect, it } from "vitest";
import { datedOn } from "../ui/webPage";

const MONDAY = { said: "lunes", day: "2026-05-04" };
const parsed = (html: string) => new DOMParser().parseFromString(html, "text/html");

describe("the day a printed page says under its title", () => {
  it("lands right after the title, which makes room for it", () => {
    const page = parsed('<article class="page"><h1>T</h1><p>x</p></article>');
    datedOn(page, { said: "lunes, 1 de mayo de 2026", day: "2026-05-01" });
    const title = page.querySelector("h1") as HTMLElement;
    const line = title.nextElementSibling as HTMLElement;
    expect(line.tagName).toBe("P");
    expect(line.className).toBe("dateline");
    expect(line.querySelector("svg")).not.toBeNull();
    expect(line.querySelector("span")?.textContent).toBe("lunes, 1 de mayo de 2026");
    expect(title.classList.contains("title-dated")).toBe(true);
    expect(line.nextElementSibling?.textContent).toBe("x");
  });

  it("changes nothing when there is no day to say", () => {
    const page = parsed('<article class="page"><h1>T</h1><p>x</p></article>');
    const was = page.body.innerHTML;
    datedOn(page, undefined);
    datedOn(page, { said: "", day: "2026-05-01" });
    expect(page.body.innerHTML).toBe(was);
  });

  it("changes nothing when the page is written as it is and draws no title", () => {
    const page = parsed('<article class="page as-written"><h1>T</h1><p>x</p></article>');
    const was = page.body.innerHTML;
    datedOn(page, MONDAY);
    expect(page.body.innerHTML).toBe(was);
  });

  it("says nothing when the first page has no title, however a later page has one", () => {
    const page = parsed(
      '<article class="page"><ul><li>x</li></ul><hr><p class="title">Second</p></article>',
    );
    const was = page.body.innerHTML;
    datedOn(page, MONDAY);
    expect(page.querySelector(".dateline")).toBeNull();
    expect(page.body.innerHTML).toBe(was);
  });

  it("lands only after the first page's title when a later page has one too", () => {
    const page = parsed(
      '<article class="page"><h1>Uno</h1><p>a</p><hr><h1>Dos</h1><p class="title">Tres</p></article>',
    );
    datedOn(page, MONDAY);
    const lines = page.querySelectorAll(".dateline");
    expect(lines).toHaveLength(1);
    expect(lines[0].previousElementSibling?.textContent).toBe("Uno");
    expect(page.querySelectorAll(".title-dated")).toHaveLength(1);
  });

  it("writes the markup an import reads back: class dateline and the day in data-day", () => {
    const page = parsed('<article class="page"><h1>T</h1><p>x</p></article>');
    datedOn(page, { said: "domingo, 6 de diciembre de 2026", day: "2026-12-06" });
    const line = page.querySelector("p.dateline") as HTMLElement;
    expect(line.getAttribute("data-day")).toBe("2026-12-06");
    expect(line.previousElementSibling?.tagName).toBe("H1");
    expect(line.querySelector("span")?.textContent).toBe("domingo, 6 de diciembre de 2026");
  });
});
