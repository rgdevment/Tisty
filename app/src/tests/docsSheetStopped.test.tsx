import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import type { Filed } from "../core";
import { fill } from "../locales";
import Docs from "../ui/Docs";

const sheet = vi.hoisted(() => ({ fails: (_name: string) => {} }));

vi.mock("../desk", async (real) => ({
  ...(await real<typeof import("../desk")>()),
  useDesk: () => ({ papersChanged: () => {} }),
  useDeskActs: () => ({ papersChanged: () => {} }),
}));
vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string) =>
    Promise.resolve(cmd === "doc_read" ? "The words of always." : null),
  ),
}));
vi.mock("../ui/Sheet", () => ({
  default: ({ value }: { value: string }) => <output aria-label="editor">{value}</output>,
}));
vi.mock("../plugins/sheets", async (real) => {
  const { useState } = await import("react");
  return {
    ...(await real<typeof import("../plugins/sheets")>()),
    useSheetHere: () => {
      const [plain, turn] = useState(false);
      const mounted = { plugin: "scribe", layout: "own", kind: "scribe/note" };
      return { plain, turn, mounted, waiting: false, before: null };
    },
  };
});
vi.mock("../plugins/PluginSheet", () => ({
  default: ({ onFailed }: { onFailed: (name: string) => void }) => {
    sheet.fails = onFailed;
    return <output aria-label="sheet" />;
  },
  SheetBorder: () => null,
}));

afterEach(cleanup);

it("shows the document as any other when the plugin that drew it stops, and says that it stopped", async () => {
  const one: Filed = {
    id: "id-one",
    file: "one",
    title: "one",
    folder: null,
    archived: false,
    away: false,
  };
  const onError = vi.fn();
  render(<Docs open="one" known={[one]} onKept={() => {}} onError={onError} />);
  await screen.findByLabelText("sheet");

  act(() => sheet.fails("Scribe"));

  expect((await screen.findByLabelText("editor")).textContent).toBe("The words of always.");
  expect(screen.queryByLabelText("sheet")).toBeNull();
  expect(onError).toHaveBeenLastCalledWith(fill("pluginSheetStopped", "Scribe"));
});
