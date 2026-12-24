import { readdirSync, readFileSync } from "node:fs";
import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import SettingsNav from "../ui/SettingsNav";

const INPUT = /<input\b[\s\S]*?\/>/g;
const SEARCHES =
  /type="search"|role="(?:combobox|searchbox)"|(?:aria-label|placeholder)=\{(?:t\("\w*(?:[Ss]earch|[Ff]ind|[Ss]ift)\w*"\)|sought\})/;
const OVERRIDES = /\b(?:autoCorrect|autoCapitalize|spellCheck)\b/;

const searchInputs = () =>
  readdirSync("src/ui", { recursive: true })
    .map(String)
    .filter((name) => name.endsWith(".tsx"))
    .flatMap((name) => {
      const body = readFileSync(`src/ui/${name}`, "utf8");
      return [...body.matchAll(INPUT)]
        .filter(([tag]) => SEARCHES.test(tag))
        .map((found) => ({
          at: `${name.replace(/\\/g, "/")}:${body.slice(0, found.index).split("\n").length}`,
          tag: found[0],
        }));
    });

describe("a search field is left as typed", () => {
  it("spreads searchField on every search input and overrides none of it", () => {
    const found = searchInputs();

    expect(found.length).toBeGreaterThanOrEqual(17);
    expect(
      found
        .filter(({ tag }) => !tag.includes("{...searchField}") || OVERRIDES.test(tag))
        .map(({ at }) => at),
    ).toEqual([]);
  });

  it("reaches the DOM with correction, capitals and spelling off", () => {
    const keeping = { attention: null, finding: "", setFinding: () => {} };
    render(<SettingsNav tab="summary" onTab={() => {}} onBack={() => {}} keeping={keeping} />);
    const field = screen.getByRole("searchbox");

    expect(field.getAttribute("autocorrect")).toBe("off");
    expect(field.getAttribute("autocapitalize")).toBe("off");
    expect(field.getAttribute("spellcheck")).toBe("false");
  });
});
