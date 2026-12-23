import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeAll, describe, expect, it, vi } from "vitest";
import type { Filed, Papers } from "../core";
import Docs from "../ui/Docs";
import Tree from "../ui/Tree";

vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string) => {
    if (cmd === "doc_read") return Promise.resolve("");
    if (cmd === "icons") return Promise.resolve(["work"]);
    return Promise.resolve(null);
  }),
}));

const known: Filed[] = [
  { id: "01A", file: "914kqe8z-0001", title: "", folder: null, archived: false, away: false },
];
const papers: Papers = { folders: [], docs: known };

// The page is loaded the first time one opens, longer than a test waits on a busy machine.
beforeAll(() => import("../ui/Sheet"), 30000);

describe("a document that was left with no title", () => {
  it("opens without taking the window down", async () => {
    render(<Docs open="914kqe8z-0001" known={known} onKept={vi.fn()} onError={vi.fn()} />);

    await waitFor(() => expect(document.querySelector(".tisty-sheet")).toBeTruthy());
  });

  it("survives being swapped for another document", async () => {
    const second: Filed[] = [
      ...known,
      {
        id: "01B",
        file: "914kqe8z-0002",
        title: "Notas",
        folder: null,
        archived: false,
        away: false,
      },
    ];
    const { rerender } = render(
      <Docs open="914kqe8z-0001" known={second} onKept={vi.fn()} onError={vi.fn()} />,
    );
    await waitFor(() => expect(document.querySelector(".tisty-sheet")).toBeTruthy());

    rerender(<Docs open="914kqe8z-0002" known={second} onKept={vi.fn()} onError={vi.fn()} />);
    rerender(<Docs open="914kqe8z-0001" known={second} onKept={vi.fn()} onError={vi.fn()} />);

    await waitFor(() => expect(document.querySelector(".tisty-sheet")).toBeTruthy());
  });

  it("can be picked from the tree", async () => {
    const onOpen = vi.fn();
    render(<Tree papers={papers} onOpen={onOpen} onFile={vi.fn()} />);

    // The tree arrives folded, so the loose ones are behind their own row.
    await userEvent.click(screen.getByRole("button", { name: "Open Unfiled" }));
    await userEvent.click(screen.getByRole("button", { name: "Untitled" }));

    expect(onOpen.mock.calls[0][0].file).toBe("914kqe8z-0001");
  });
});
