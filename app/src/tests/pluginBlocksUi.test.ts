import type { OpenPlugin } from "tisty-api";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("../core", () => ({ copiedHtml: () => Promise.resolve() }));
vi.mock("../api/plugins", () => ({ pluginCall: vi.fn().mockResolvedValue({}) }));
vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn((into: HTMLElement) => {
      const frame = into.ownerDocument.createElement("iframe");
      into.append(frame);
      const stop = vi.fn();
      return { frame, bridge: { call: vi.fn(), stop, stopped: false }, stop };
    }),
  };
});

import { pluginBlocks } from "../plugins/blocks";
import { setOpen } from "../plugins/host";
import { lookNow, onLook } from "../plugins/look";
import { chosenWhole, copiedAs } from "../ui/copying";
import { patched } from "../ui/pagePatching";
import { near } from "./nearing";

const good: OpenPlugin = {
  id: "charts",
  name: "c",
  granted: ["ui.blocks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: "chart", title: "T", entry: "b.html" }],
  },
};

afterEach(() => {
  setOpen(null);
  document.body.innerHTML = "";
});

describe("pagePatching with a plugin block", () => {
  it("asks for the whole page when a changed block holds a declared fence", () => {
    setOpen([good]);
    document.body.innerHTML =
      '<article class="page"><p data-at="0-4"><span data-src="0-4">One.</span></p><p data-at="6-10"><span data-src="6-10">Two.</span></p></article>';
    const sheet = document.querySelector(".page") as Element;
    const laid = patched(
      sheet,
      near({
        spans: [
          [0, 4],
          [6, 30],
        ],
        from: 1,
        to: 2,
        html: '<figure class="code" data-at="6-30"><pre><code class="language-chart">x</code></pre></figure>',
      }),
      0,
    );
    expect(laid).toBeNull();
  });

  it("asks for the whole page for a drawn plugin block too", () => {
    document.body.innerHTML =
      '<article class="page"><p data-at="0-4"><span data-src="0-4">One.</span></p><p data-at="6-10"><span data-src="6-10">Two.</span></p></article>';
    const sheet = document.querySelector(".page") as Element;
    expect(
      patched(
        sheet,
        near({
          spans: [
            [0, 4],
            [6, 30],
          ],
          from: 1,
          to: 2,
          html: '<figure class="plugin-block" data-at="6-30"></figure>',
        }),
        0,
      ),
    ).toBeNull();
  });
});

describe("copying a plugin block", () => {
  it("gives back its fence", () => {
    const page = document.createElement("div");
    page.className = "page";
    page.innerHTML =
      '<figure class="code" data-at="0-9"><pre><code class="language-chart:bar">a &lt; b</code></pre></figure>';
    document.body.append(page);
    pluginBlocks(
      document,
      [good].map((p) => ({
        ...p,
        contributes: {
          ...p.contributes,
          blocks: [{ language: "chart:bar", title: "T", entry: "b.html" }],
        },
      })),
    );
    const drawn = page.querySelector("figure.plugin-block") as Element;
    expect(drawn).not.toBeNull();
    const copied = copiedAs("", chosenWhole([drawn]));
    expect(copied.plain).toContain("```chart:bar\na < b\n```");
    expect(copied.html).toContain('<code class="language-chart:bar">a &lt; b</code>');
    expect(copied.html).not.toContain("iframe");
  });
});

describe("look in another document", () => {
  const other = () => document.implementation.createHTMLDocument("o");

  it("lookNow reads dark from the class of that root", () => {
    const doc = other();
    expect(lookNow(doc.documentElement).dark).toBe(false);
    doc.documentElement.classList.add("dark");
    expect(lookNow(doc.documentElement).dark).toBe(true);
  });

  it("onLook fires on an attribute change of that root", async () => {
    const doc = other();
    const hear = vi.fn();
    const stop = onLook(hear, doc.documentElement);
    doc.documentElement.classList.add("dark");
    await new Promise((r) => setTimeout(r, 0));
    expect(hear).toHaveBeenCalledTimes(1);
    expect(hear.mock.calls[0][0].dark).toBe(true);
    stop();
    doc.documentElement.classList.remove("dark");
    await new Promise((r) => setTimeout(r, 0));
    expect(hear).toHaveBeenCalledTimes(1);
  });
});
