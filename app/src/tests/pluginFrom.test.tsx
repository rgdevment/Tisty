import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/events", () => ({ onTold: async () => () => undefined }));

import { adopt, t } from "../locales";
import { type Asked, askPerson } from "../plugins/asking";
import PluginAsking from "../ui/PluginAsking";

type From = Asked["from"];

const write = {
  does: "changes",
  at: "C:/a.md",
  title: null,
  lines: [],
  onlyEndings: false,
  endings: false,
} as const;
const script = { name: "a.sh", with: "bash", script: "ls", lines: 1, seconds: 9 };
const lacks = { by: "person", permission: "docs.write", ask: "settings" } as const;

const questions = (from: From): Asked[] => [
  { kind: "targets", plugin: "Acme", from, granted: [], targets: [] },
  { kind: "write", plugin: "Acme", from, ...write },
  { kind: "process", plugin: "Acme", from, ...script },
  { kind: "permission", plugin: "Acme", from, lacks, folders: [] } as Asked,
];

const shown = async (asked: Asked) => {
  const gone = new AbortController();
  render(<PluginAsking />);
  act(() => void askPerson(asked, async () => undefined, gone.signal));
  const dialog = await screen.findByRole("dialog");
  const line = dialog.querySelector("[data-plugin-from]");
  expect(document.getElementById(dialog.getAttribute("aria-describedby") ?? "")).toBe(
    line?.parentElement,
  );
  const [said, amber] = [line?.textContent, line?.classList.contains("text-hue-amber")];
  act(() => gone.abort());
  cleanup();
  return { said, amber };
};

beforeEach(() => adopt("es"));
afterEach(() => {
  cleanup();
  adopt("en");
});

describe("where the plugin that asks comes from", () => {
  it("is said in every question, with the id that is its alone", async () => {
    for (const asked of questions({ id: "acme-notes", provenance: "loose" })) {
      expect(await shown(asked), asked.kind).toEqual({
        said: `acme-notes · ${t("pluginFromLoose")}`,
        amber: true,
      });
    }
  });

  it("warns in amber only about one nobody reviewed or listed", async () => {
    const [asked] = questions({ id: "acme-notes", provenance: "listed" });

    expect(await shown(asked)).toEqual({
      said: `acme-notes · ${t("pluginFromListed")}`,
      amber: false,
    });
  });

  it("is Tisty alone for one of its own", async () => {
    const [asked] = questions({ id: "agents", provenance: "reviewedToChangeTisty" });

    expect(await shown(asked)).toEqual({
      said: t("pluginFromReviewedToChangeTisty"),
      amber: false,
    });
  });

  it("counts one that does not say it as one nobody reviewed", async () => {
    const [asked] = questions({ id: "acme-notes" });

    expect(await shown(asked)).toEqual({
      said: `acme-notes · ${t("pluginFromLoose")}`,
      amber: true,
    });
  });
});
