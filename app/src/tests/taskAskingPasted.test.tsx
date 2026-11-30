import { renderHook } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { Filed } from "../core";
import { PASTED_UP_TO } from "../kept";
import { useTaskAsks } from "../ui/taskAsking";

vi.mock("@tauri-apps/plugin-dialog", () => ({ open: () => Promise.resolve(null) }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, _args?: unknown, options?: { headers: Record<string, string> }) => {
    if (cmd !== "attach_pasted_part") return Promise.resolve(null);
    if (options?.headers["x-abort"] === "1") return Promise.resolve("");
    if (options?.headers["x-last"] !== "1") return Promise.resolve("");
    const name = decodeURIComponent(options?.headers["x-name"] ?? "");
    if (name === "roto.png") return Promise.reject({ code: "cannotRead", name });
    return Promise.resolve(`![${name}](${name})`);
  },
  convertFileSrc: (path: string) => path,
}));

const papers: readonly Filed[] = [];

describe("files pasted on a task's page", () => {
  it("keeps them as attachments, as a document's page does", async () => {
    const told: unknown[] = [];
    const { result } = renderHook(() => useTaskAsks(papers, (said) => told.push(said)));
    const kept = await result.current.asking?.pasted?.([new File(["x"], "captura.png")]);
    expect(kept).toBe("![captura.png](captura.png)");
    expect(told).toEqual([]);
  });

  it("says so when one cannot be kept, and keeps the rest", async () => {
    const told: unknown[] = [];
    const { result } = renderHook(() => useTaskAsks(papers, (said) => told.push(said)));
    const kept = await result.current.asking?.pasted?.([
      new File(["x"], "roto.png"),
      new File(["x"], "bien.png"),
    ]);
    expect(kept).toBe("![bien.png](bien.png)");
    expect(told).toHaveLength(1);
  });

  it("refuses one too big before reading it", async () => {
    const told: unknown[] = [];
    const { result } = renderHook(() => useTaskAsks(papers, (said) => told.push(said)));
    const huge = new File(["x"], "enorme.mov");
    Object.defineProperty(huge, "size", { value: PASTED_UP_TO + 1 });
    const read = vi.spyOn(huge, "slice");
    expect(await result.current.asking?.pasted?.([huge])).toBe("");
    expect(read).not.toHaveBeenCalled();
    expect(told).toHaveLength(1);
  });
});
