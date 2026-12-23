import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";
import { HUE_TOKENS, lookNow, onLook, THEME_TOKENS } from "../plugins/look";

const here = dirname(fileURLToPath(import.meta.url));
const root = document.documentElement;

afterEach(() => {
  root.removeAttribute("data-theme");
  root.removeAttribute("style");
  document.head.replaceChildren();
  document.body.replaceChildren();
  adopt("en");
});

const flush = () => new Promise<void>((done) => setTimeout(done, 0));

describe("THEME_TOKENS", () => {
  it("matches, in order, the tokens the Rust side names", () => {
    const source = readFileSync(join(here, "../../../crates/tisty-plugin/src/theme.rs"), "utf8");
    const body = source.slice(source.indexOf("pub fn name(self)"));
    const block = body.slice(0, body.indexOf("\n    }\n"));
    const names = [...block.matchAll(/Self::\w+ => "([^"]+)"/g)].map((one) => one[1]);
    expect(names).toHaveLength(14);
    expect([...THEME_TOKENS]).toEqual(names);
  });
});

describe("HUE_TOKENS", () => {
  it("names the twelve hues in order", () => {
    expect([...HUE_TOKENS]).toEqual([
      "red",
      "orange",
      "amber",
      "green",
      "teal",
      "blue",
      "indigo",
      "purple",
      "pink",
      "brown",
      "gray",
      "coral",
    ]);
  });
});

describe("lookNow", () => {
  it("reads the hues, trimmed, and leaves the unset ones empty", () => {
    root.style.setProperty("--tisty-hue-teal", " #0aa ");
    root.style.setProperty("--tisty-hue-coral", "rgb(9, 8, 7)");
    const { hues } = lookNow();
    expect(hues.teal).toBe("#0aa");
    expect(hues.coral).toBe("rgb(9, 8, 7)");
    expect(hues.red).toBe("");
    expect(Object.keys(hues)).toEqual([...HUE_TOKENS]);
  });

  it("reads urgent and lift, trimmed", () => {
    root.style.setProperty("--tisty-urgent", " #f00 ");
    root.style.setProperty("--tisty-lift", "0 1px 2px #000");
    const look = lookNow();
    expect(look.urgent).toBe("#f00");
    expect(look.lift).toBe("0 1px 2px #000");
  });

  const sheet = () => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    return (frame.contentDocument as Document).documentElement;
  };

  it("fills in from the window the colours a sheet does not name, and keeps those it does", () => {
    root.dataset.theme = "dark";
    root.style.setProperty("--tisty-bg", "#111");
    root.style.setProperty("--tisty-ink", "#eee");
    const page = sheet();
    page.classList.add("dark");
    page.style.setProperty("--tisty-ink", "#ddd");
    const { theme, dark } = lookNow(page);
    expect(dark).toBe(true);
    expect(theme.bg).toBe("#111");
    expect(theme.ink).toBe("#ddd");
  });

  it("takes nothing from a dark window for a sheet that is light", () => {
    root.dataset.theme = "dark";
    root.style.setProperty("--tisty-bg", "#111");
    const { theme, dark } = lookNow(sheet());
    expect(dark).toBe(false);
    expect(theme.bg).toBe("");
  });

  it("leaves urgent and lift empty when unset", () => {
    const look = lookNow();
    expect(look.urgent).toBe("");
    expect(look.lift).toBe("");
  });

  it("reads the set variables, trimmed, and leaves the others empty", () => {
    root.style.setProperty("--tisty-bg", " #101010 ");
    root.style.setProperty("--tisty-accent-soft", "rgb(1, 2, 3)");
    const { theme } = lookNow();
    expect(theme.bg).toBe("#101010");
    expect(theme["accent-soft"]).toBe("rgb(1, 2, 3)");
    expect(theme.ink).toBe("");
    expect(Object.keys(theme)).toEqual([...THEME_TOKENS]);
  });

  it("reads the dark flag from the root theme", () => {
    expect(lookNow().dark).toBe(false);
    root.dataset.theme = "dark";
    expect(lookNow().dark).toBe(true);
    root.dataset.theme = "light";
    expect(lookNow().dark).toBe(false);
  });

  it("reads the language from the locale", () => {
    adopt("es-CL");
    expect(lookNow().language).toBe("es-CL");
  });

  it("reads from the root it is given", () => {
    const other = document.createElement("div");
    other.dataset.theme = "dark";
    other.style.setProperty("--tisty-ink", "#fff");
    document.body.append(other);
    const look = lookNow(other);
    expect(look.dark).toBe(true);
    expect(look.theme.ink).toBe("#fff");
    other.remove();
  });
});

describe("onLook", () => {
  it("fires on a data-theme change", async () => {
    const hear = vi.fn();
    const leave = onLook(hear);
    root.dataset.theme = "dark";
    await flush();
    expect(hear).toHaveBeenCalledTimes(1);
    expect(hear.mock.calls[0][0].dark).toBe(true);
    leave();
  });

  it("fires when a style added to the head changes a token", async () => {
    const hear = vi.fn();
    const leave = onLook(hear);
    const style = document.createElement("style");
    style.textContent = ":root { --tisty-bg: #123456; }";
    document.head.append(style);
    await flush();
    expect(hear).toHaveBeenCalledTimes(1);
    expect(hear.mock.calls[0][0].theme.bg).toBe("#123456");
    leave();
  });

  it("does not fire when nothing the look holds changed", async () => {
    const hear = vi.fn();
    const leave = onLook(hear);
    root.setAttribute("class", "other");
    root.dataset.theme = "light";
    document.head.append(document.createElement("style"));
    await flush();
    expect(hear).not.toHaveBeenCalled();
    leave();
  });

  it("fires on a tongue change", () => {
    const hear = vi.fn();
    const leave = onLook(hear);
    adopt("es-CL");
    expect(hear).toHaveBeenCalledTimes(1);
    expect(hear.mock.calls[0][0].language).toBe("es-CL");
    leave();
  });

  it("stops after the unsubscribe", async () => {
    const hear = vi.fn();
    const leave = onLook(hear);
    leave();
    root.dataset.theme = "dark";
    adopt("es-CL");
    await flush();
    expect(hear).not.toHaveBeenCalled();
  });
});
