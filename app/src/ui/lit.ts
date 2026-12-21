// Tisty's own names are written for the root and other surfaces at once; a plugin's theme and the dark one never name the bare root.
const forRoot = (selector: string): boolean =>
  selector.split(",").some((one) => one.trim() === ":root");

// A page read elsewhere is read on white, whichever theme the window wears here.
export const lit = (): string => {
  const found: string[] = [];
  for (const sheet of Array.from(document.styleSheets)) {
    let rules: CSSRuleList;
    try {
      rules = sheet.cssRules;
    } catch {
      continue;
    }
    for (const rule of Array.from(rules)) {
      if (!(rule instanceof CSSStyleRule) || !forRoot(rule.selectorText)) continue;
      for (const name of Array.from(rule.style))
        if (name.startsWith("--tisty-"))
          found.push(`${name}:${rule.style.getPropertyValue(name).trim()}`);
    }
  }
  return found.filter((one) => !/[<>{}]/.test(one)).join(";");
};
