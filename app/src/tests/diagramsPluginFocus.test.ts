import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { above } from "./above";

const css = (name: string) =>
  readFileSync(above(`core-plugins/diagrams/${name}`), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");

const ringOf = (name: string) => {
  const sheet = css(name);
  const rule = /(?:^|\n)((?::where\()?:focus-visible[^{}]*)\{([^}]*)\}/.exec(sheet);
  return { reaches: rule?.[1].trim() ?? "", wears: rule?.[2] ?? "" };
};

const reached = (reaches: string, html: string) => {
  const room = document.createElement("div");
  room.innerHTML = html;
  return room.firstElementChild?.matches(reaches.replace(":focus-visible", "*")) ?? false;
};

describe("the ring of what the keyboard reaches in the frames of Diagrams", () => {
  it.each(["src/window.css", "sdk/look.css"])(
    "is the accent's, out of any layer, in %s",
    (name) => {
      const { reaches, wears } = ringOf(name);
      expect(wears).toMatch(/outline: 2px solid var\(--tisty-accent\b/);
      expect(reached(reaches, "<button>a</button>")).toBe(true);
    },
  );

  it("is on a box to tick and a list, and not on a field that shows the accent on its edge", () => {
    const { reaches } = ringOf("src/window.css");
    expect(reached(reaches, '<input type="checkbox">')).toBe(true);
    expect(reached(reaches, "<select></select>")).toBe(true);
    expect(reached(reaches, "<textarea></textarea>")).toBe(false);
    expect(reached(reaches, "<input>")).toBe(false);
  });

  it("is not on the options of a menu, which mark the one the person is at", () => {
    expect(css("src/ui/menu.css")).toMatch(/\.menu button:focus \{\s*outline: none;/);
  });
});
