import { afterEach, describe, expect, it } from "vitest";
import frameCss from "../src/frame.css?raw";

const reaching = (one: Element, rules: CSSRuleList): string[] =>
  [...rules].flatMap((rule) => {
    if (rule instanceof CSSStyleRule)
      return one.matches(rule.selectorText) ? [rule.selectorText] : [];
    return "cssRules" in rule ? reaching(one, rule.cssRules as CSSRuleList) : [];
  });

describe("the frame around the page", () => {
  afterEach(() => {
    document.head.replaceChildren();
    document.body.replaceChildren();
  });

  it("dresses its own notice and leaves the notes of a drawing as they were drawn", () => {
    const style = document.createElement("style");
    style.textContent = frameCss;
    document.head.append(style);
    document.body.innerHTML = '<p class="note"></p><svg><rect class="note"></rect></svg>';
    const rules = (style.sheet as CSSStyleSheet).cssRules;

    const noted = (one: Element) => reaching(one, rules).filter((said) => said.includes("note"));
    expect(noted(document.querySelector("p") as Element)).toHaveLength(2);
    expect(noted(document.querySelector("rect") as Element)).toEqual([]);
  });
});
