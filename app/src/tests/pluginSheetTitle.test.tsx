import { render, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { BlockReach } from "../plugins/blocks";
import Sheet from "../ui/Sheet";

const reached: (BlockReach | undefined)[] = [];

vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));
vi.mock("../plugins/blocks", async (original) => ({
  ...(await original<typeof import("../plugins/blocks")>()),
  pluginBlocks: (_page: Document, _plugins: unknown, reach?: BlockReach) => {
    reached.push(reach);
    return [];
  },
}));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) =>
    Promise.resolve(
      cmd === "doc_drawn" || cmd === "doc_placed"
        ? new TextEncoder().encode('<p data-at="0-5">words</p>').buffer
        : null,
    ),
  convertFileSrc: (path: string) => path,
}));

describe("the title a page lends the blocks of its plugins", () => {
  it("is the document's as it stands when asked, not as it was drawn", async () => {
    const sheet = (label: string) => (
      <Sheet onAside={() => {}} value="words" label={label} onWrite={() => {}} />
    );
    const view = render(sheet("First"));
    const frame = await waitFor(() => {
      const found = Array.from(view.container.querySelectorAll("iframe")).find((one) =>
        one.srcdoc.includes("words"),
      );
      expect(found).toBeTruthy();
      return found as HTMLIFrameElement;
    });
    const page = frame.contentDocument as Document;
    page.open();
    page.write(frame.srcdoc);
    page.close();
    frame.dispatchEvent(new Event("load"));
    await waitFor(() => expect(reached.length).toBeGreaterThan(0));
    const lent = reached[reached.length - 1];
    expect(lent?.title?.()).toBe("First");

    view.rerender(sheet("Second"));

    expect(lent?.title?.()).toBe("Second");
  });
});
