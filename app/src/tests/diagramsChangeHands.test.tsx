import { act, render, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

vi.mock("mermaid", () => ({
  default: {
    initialize: () => {},
    render: async (_: string, source: string) => ({
      svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><text>${source}</text></svg>`,
    }),
  },
}));
vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async () => null,
  convertFileSrc: (path: string) => path,
}));
vi.mock("../plugins/frame", () => ({
  mountPlugin: (into: HTMLElement) => {
    const frame = into.ownerDocument.createElement("iframe");
    into.append(frame);
    return { frame, bridge: { call: vi.fn(), stop() {}, stopped: false }, stop() {} };
  },
}));

import { useTistyDrawsMermaid } from "../plugins/handed";
import { setOpen } from "../plugins/host";
import { tellWent } from "../plugins/went";
import Page from "../ui/Page";

const official = {
  id: "diagrams",
  name: "Diagrams",
  granted: ["ui.blocks"],
  lentEverywhere: true,
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: "mermaid", title: "Diagram", entry: "b.html" }],
  },
} as unknown as OpenPlugin;

const draw = async (body: string) =>
  `<figure class="diagram" data-at="0-9"><pre><code class="language-mermaid">${body}</code></pre></figure>`;

const opened = vi.fn();
function Shown() {
  const own = useTistyDrawsMermaid();
  return (
    <Page
      file="a"
      body="gantt"
      draw={draw}
      label="x"
      zoom={1}
      onDoc={() => {}}
      onLanguage={() => {}}
      onDiagram={own ? opened : undefined}
    />
  );
}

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

afterEach(() => {
  tellWent([]);
  setOpen(null);
});

it("changes hands on the page in view, with the buttons of whoever draws it and nobody else's", async () => {
  const page = await loaded(render(<Shown />).container);
  const seen = () => {
    const figure = page.querySelector("figure");
    return {
      kind: figure?.className,
      drawn: figure?.querySelector("svg text")?.textContent ?? null,
      opens: page.querySelectorAll(".diagram-bar").length,
      language: page.querySelectorAll(".code-lang").length,
    };
  };
  const CODE = { kind: "code", drawn: null, opens: 0, language: 1 };
  const TISTYS = { kind: "diagram drawn", drawn: "gantt", opens: 1, language: 0 };
  expect(seen()).toEqual(CODE);

  act(() => setOpen([]));
  await waitFor(() => expect(seen()).toEqual(TISTYS));

  act(() => setOpen([official]));
  expect(seen()).toMatchObject({ kind: "plugin-block", opens: 0, language: 0 });

  act(() => setOpen([]));
  await waitFor(() => expect(seen()).toEqual(TISTYS));

  act(() => {
    tellWent(["diagrams"]);
    setOpen([]);
  });
  expect(seen()).toEqual(CODE);
});
