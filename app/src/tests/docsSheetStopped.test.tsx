import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import type { Filed } from "../core";
import { fill, t } from "../locales";
import Docs from "../ui/Docs";

const sheet = vi.hoisted(() => ({
  fails: (_name: string) => {},
  body: "The words of always.",
  waits: false,
}));

const one: Filed = {
  id: "id-one",
  file: "one",
  title: "one",
  folder: null,
  archived: false,
  away: false,
};

vi.mock("../desk", async (real) => ({
  ...(await real<typeof import("../desk")>()),
  useDesk: () => ({ papersChanged: () => {} }),
  useDeskActs: () => ({ papersChanged: () => {} }),
}));
vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string) =>
    Promise.resolve(cmd === "doc_read" ? sheet.body : null),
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
      const mounted = sheet.waits ? null : { plugin: "scribe", layout: "own", kind: "scribe/note" };
      return { plain, turn, mounted, waiting: sheet.waits, before: null };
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

afterEach(() => {
  cleanup();
  sheet.body = "The words of always.";
  sheet.waits = false;
});

it("shows the document as any other when the plugin that drew it stops, and says that it stopped", async () => {
  const onError = vi.fn();
  render(<Docs open="one" known={[one]} onKept={() => {}} onError={onError} />);
  await screen.findByLabelText("sheet");

  act(() => sheet.fails("Scribe"));

  expect((await screen.findByLabelText("editor")).textContent).toBe("The words of always.");
  expect(screen.queryByLabelText("sheet")).toBeNull();
  expect(onError).toHaveBeenLastCalledWith(fill("pluginSheetStopped", "Scribe"));
});

const NOTES = "---\nview: notes\n---\n\n# Board\n\n> [!IDEA] one\n> x";
const ownNotes = () => screen.queryByRole("button", { name: t("notesAsNotes") });

it("offers no way back to the notes of Tisty while a plugin draws them, as its border has its own", async () => {
  sheet.body = NOTES;
  render(<Docs open="one" known={[one]} onKept={() => {}} onError={() => {}} />);
  await screen.findByLabelText("sheet");

  act(() => sheet.fails("Scribe"));

  await screen.findByLabelText("editor");
  expect(ownNotes()).toBeNull();
});

it("draws no notes of its own until it is known whether a plugin draws them", async () => {
  sheet.body = NOTES;
  sheet.waits = true;
  render(<Docs open="one" known={[one]} onKept={() => {}} onError={() => {}} />);

  await act(async () => {
    await new Promise((done) => setTimeout(done, 200));
  });

  expect(screen.queryByRole("button", { name: t("notesAsText") })).toBeNull();
  expect(screen.queryByLabelText("editor")).toBeNull();
});
