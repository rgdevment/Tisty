import { afterEach, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import { pluginBlocks } from "../plugins/blocks";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));

const charts: OpenPlugin = {
  id: "charts",
  name: "Charts",
  granted: ["ui.blocks"],
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [{ language: "chart", title: "Chart", entry: "ui/block.html" }],
  },
};

afterEach(() => {
  document.body.replaceChildren();
});

it("hears from its own frame how tall a block wants to be", async () => {
  document.body.innerHTML =
    '<figure class="code" data-at="0-5"><pre><code class="language-chart">a</code></pre></figure>';
  pluginBlocks(document, [charts]);
  const frame = document.querySelector("iframe") as HTMLIFrameElement;
  const handed = vi
    .spyOn(frame.contentWindow as Window, "postMessage")
    .mockImplementation(() => {});
  frame.dispatchEvent(new Event("load"));
  const [port] = (handed.mock.calls[0] as unknown[])[2] as MessagePort[];
  const answer = new Promise((done) => {
    port.onmessage = ({ data }) => {
      const said = JSON.parse(data);
      if (said.id === 1) done(said);
    };
  });
  port.postMessage(
    JSON.stringify({ jsonrpc: "2.0", id: 1, method: "block.resize", params: { height: 260 } }),
  );

  expect(await answer).toEqual({ jsonrpc: "2.0", id: 1, result: null });
  expect(frame.style.height).toBe("260px");
});
