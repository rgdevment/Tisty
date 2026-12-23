import { act, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const rust = vi.hoisted(() => ({
  lent: {} as Record<string, string[]>,
  drawn: new Map<string, Promise<string>>(),
}));

vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async () => null,
  convertFileSrc: (path: string) => path,
}));
vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginCancel: vi.fn(async () => undefined),
  callToken: () => "token",
  pluginBlocksLent: async () => ({ ...rust.lent }),
}));

const got: string[] = [];
vi.mock("../plugins/frame", async (original) => ({
  ...(await original<typeof import("../plugins/frame")>()),
  mountPlugin: (
    into: HTMLElement,
    _: unknown,
    { methods }: { methods: Record<string, { run(args: unknown): Promise<unknown> }> },
  ) => {
    void methods["block.get"]
      .run(null)
      .then((said) => got.push((said as { source: string }).source));
    const frame = into.ownerDocument.createElement("iframe");
    into.append(frame);
    const stop = vi.fn();
    return { frame, bridge: { call: vi.fn(), stop, stopped: false }, stop };
  },
}));

import { setOpen } from "../plugins/host";
import Page from "../ui/Page";

const community = {
  id: "charts",
  name: "Charts",
  granted: ["ui.blocks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: "charts", title: "Chart", entry: "b.html" }],
  },
};
const draw = (body: string) =>
  rust.drawn.get(body) ??
  Promise.resolve(
    `<figure class="code" data-at="0-9"><pre><code class="language-charts">${body}</code></pre></figure>`,
  );
const shown = (file: string, body: string) => (
  <Page file={file} body={body} draw={draw} label="x" zoom={1} onDoc={() => {}} />
);

const loaded = async (container: HTMLElement) => {
  const frame = await waitFor(() => {
    const found = container.querySelector("iframe");
    expect(found?.srcdoc).toContain("<article");
    return found as HTMLIFrameElement;
  });
  const page = frame.contentDocument as Document;
  page.open();
  page.write(frame.srcdoc);
  page.close();
  act(() => void frame.dispatchEvent(new Event("load")));
  return page;
};
const settles = () => act(() => new Promise<void>((done) => setTimeout(done, 20)));

beforeEach(() => {
  rust.lent = {};
  rust.drawn.clear();
  got.length = 0;
  setOpen([community]);
});
afterEach(() => setOpen(null));

describe("a page that stays in view while the next document is drawn", () => {
  it("is never lent by the rule of the document that comes", async () => {
    rust.lent = { hidden: [], open: ["charts"] };
    const view = render(shown("hidden", "secret"));
    const page = await loaded(view.container);
    await settles();
    expect(page.querySelector("figure.code")).not.toBeNull();

    rust.drawn.set("next", new Promise(() => {}));
    view.rerender(shown("open", "next"));
    await settles();
    expect(page.querySelector("figure.code")?.textContent).toBe("secret");
    expect(got).toEqual([]);
  });

  it("keeps its drawings until then", async () => {
    rust.lent = { open: ["charts"], hidden: [] };
    const view = render(shown("open", "mine"));
    const page = await loaded(view.container);
    await waitFor(() => expect(got).toEqual(["mine"]));

    rust.drawn.set("next", new Promise(() => {}));
    view.rerender(shown("hidden", "next"));
    await settles();
    expect(page.querySelector("figure.plugin-block")).not.toBeNull();
    expect(got).toEqual(["mine"]);
  });

  it("draws the blocks of a new page once its first save gives it a file", async () => {
    rust.lent = { saved: ["charts"] };
    const view = render(shown("unwritten:task", "first"));
    const page = await loaded(view.container);
    await settles();
    expect(page.querySelector("figure.code")).not.toBeNull();

    view.rerender(shown("saved", "first"));
    await waitFor(() => expect(got).toEqual(["first"]));
    expect(page.querySelector("figure.plugin-block")).not.toBeNull();
  });
});
