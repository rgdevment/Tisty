import { cleanup, render, waitFor } from "@testing-library/react";
import type { ComponentProps, ReactElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

const FENCE =
  '<figure class="code" data-at="0-20"><pre><code class="language-chart">a</code></pre></figure>';
const PRINT = "a".repeat(64);
const VERSION = {
  print: PRINT,
  bytes: 10,
  replaced: "2026-12-20T10:00:00Z",
  wrote: "2026-12-20T09:00:00Z",
  by: "me",
  here: true,
  keptBy: "here",
};
const mounted = vi.hoisted(() => [] as string[]);

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (path: string) => path,
  invoke: (cmd: string) => {
    switch (cmd) {
      case "doc_drawn":
      case "diary_laid":
        return Promise.resolve(new TextEncoder().encode(FENCE).buffer);
      case "help_drawn":
        return Promise.resolve(FENCE);
      case "help_anchors":
        return Promise.resolve([[]]);
      case "doc_versions":
        return Promise.resolve({ versions: [VERSION], kept: 1 });
      case "doc_version":
      case "agent_doc":
        return Promise.resolve("words");
      case "doc_compared":
        return Promise.resolve({ kind: "drawn", html: FENCE, gone: 1, came: 1 });
      default:
        return Promise.resolve(null);
    }
  },
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: () => Promise.resolve(() => {}) }));
vi.mock("../plugins/frame", () => ({
  mountPlugin: (into: HTMLElement, plugin: { page: string }) => {
    mounted.push(plugin.page);
    const frame = into.ownerDocument.createElement("iframe");
    into.append(frame);
    const call = async () => ({
      svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20"><text>a</text></svg>',
    });
    return { frame, bridge: { stopped: false, call, stop: () => {} }, stop: () => frame.remove() };
  },
}));

import { forgetPictures } from "../plugins/gallery";
import { setOpen } from "../plugins/host";
import { DWELLS_MS } from "../plugins/pictureBlock";
import DiaryView from "../ui/DiaryView";
import Earlier from "../ui/Earlier";
import EarlierCompared from "../ui/EarlierCompared";
import { CopyShown } from "../ui/EarlierCopies";
import HelpArticle from "../ui/HelpArticle";
import MarkdownArticle from "../ui/MarkdownArticle";
import Page from "../ui/Page";

const charts = {
  id: "charts",
  name: "charts",
  granted: ["ui.blocks"],
  lentEverywhere: true,
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: "chart", title: "Chart", entry: "b.html", picture: "p.html" }],
  },
} as unknown as OpenPlugin;

const nothing = () => {};
const kept = () => Promise.resolve();
const entry = { slug: "a", title: "A" } as ComponentProps<typeof HelpArticle>["entry"];
const topic = { slug: "t", body: "words", heading: "T" } as ComponentProps<
  typeof MarkdownArticle
>["topic"];
const copy = { at: "CLAUDE.md", n: 1, bytes: 4 } as ComponentProps<typeof CopyShown>["one"];

const reached = async (shown: ReactElement) => {
  const { container } = render(shown);
  const frame = await waitFor(() => {
    const one = container.querySelector<HTMLIFrameElement>("iframe[srcdoc]");
    expect(one?.srcdoc).toContain("language-chart");
    return one as HTMLIFrameElement;
  });
  const page = frame.contentDocument as Document;
  page.open();
  page.write(frame.srcdoc);
  page.close();
  frame.dispatchEvent(new Event("load"));
  const block = await waitFor(() => {
    const one = page.querySelector<HTMLElement>("figure.plugin-block.drawn");
    expect(one).toBeTruthy();
    return one as HTMLElement;
  });
  const View = page.defaultView as Window & typeof globalThis;
  const over = (kind: string) => {
    const event = new View.Event(kind, { bubbles: true });
    Object.defineProperty(event, "pointerType", { value: "mouse" });
    block.dispatchEvent(event);
  };
  for (const kind of ["pointerenter", "pointermove", "pointerdown"]) over(kind);
  block.querySelector<HTMLElement>(".plugin-block-picture")?.focus();
  await new Promise((done) => setTimeout(done, DWELLS_MS + 60));
  return block;
};

beforeEach(() => {
  mounted.length = 0;
  setOpen([charts]);
});
afterEach(() => {
  cleanup();
  setOpen(null);
  forgetPictures(charts.id);
});

describe("a block its plugin draws as a picture", () => {
  it.each<[string, ReactElement]>([
    [
      "the diary",
      <DiaryView
        above={null}
        key="diary"
        file="a3f1-0011"
        body="words"
        title="December"
        book="2026"
        fresh={0}
        writable
        onDoc={nothing}
        onTask={nothing}
        onBefore={kept}
        onWritten={nothing}
        onError={nothing}
      />,
    ],
    [
      "a help page",
      <HelpArticle
        key="help"
        entry={entry}
        body="words"
        pictures={null}
        anchor={null}
        onOpen={nothing}
        onOutline={nothing}
        spanish={false}
      />,
    ],
    [
      "the Markdown guide",
      <MarkdownArticle
        key="guide"
        topic={topic}
        topics={[topic]}
        anchor={null}
        onOpen={nothing}
        onHelp={nothing}
        spanish={false}
        onOutline={nothing}
      />,
    ],
    [
      "an earlier version",
      <Earlier
        key="earlier"
        doc="d"
        title="A"
        onBack={kept}
        onEmptied={nothing}
        onClose={nothing}
        onError={nothing}
      />,
    ],
    [
      "two versions compared",
      <EarlierCompared
        key="compared"
        doc="d"
        was={PRINT}
        now={null}
        between="a and b"
        label="A"
        ready={kept}
        onWhole={nothing}
        onError={nothing}
      />,
    ],
    ["a copy of a rule file", <CopyShown key="copy" doc="d" one={copy} onError={nothing} />],
  ])("stays that picture on %s, with nothing of the plugin's to press", async (_, shown) => {
    const block = await reached(shown);

    expect(mounted).toContain("block-picture");
    expect(mounted).not.toContain("block");
    expect(block.querySelector("iframe")).toBeNull();
  });

  it("opens its own frame on the page of a document", async () => {
    await reached(<Page body="words" label="A" onDoc={nothing} blocks={{}} />);

    expect(mounted).toContain("block");
  });
});
