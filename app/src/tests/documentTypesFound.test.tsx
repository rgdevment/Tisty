import { cleanup, render, screen } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
import { adopt, t } from "../locales";
import Found from "../ui/Found";

const ipc = vi.hoisted(() => ({ types: [] as unknown[] }));

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) =>
    Promise.resolve(
      cmd === "document_types" ? { types: ipc.types, from: null, behind: [] } : undefined,
    ),
}));

beforeEach(() => adopt("en"));

const row = () => screen.queryByRole("button", { name: new RegExp(t("docTypes")) });
const search = () => render(<Found asked={t("docTypes")} onLand={() => {}} />);

it("finds the types of document only while some plugin declares one", async () => {
  ipc.types = [{ kind: "sketch" }];
  search();
  expect(await screen.findByRole("button", { name: new RegExp(t("docTypes")) })).toBeTruthy();

  cleanup();
  ipc.types = [];
  search();
  await vi.waitFor(() => expect(row()).toBeNull());
});
