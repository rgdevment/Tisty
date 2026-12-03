import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Task } from "../core";
import History from "../ui/History";

const { drawing } = vi.hoisted(() => ({ drawing: vi.fn() }));

vi.mock("../core", async (original) => ({
  ...(await original<typeof import("../core")>()),
  noteDrawn: drawing,
  mendsIn: () => Promise.resolve([]),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

const NOTE = 'Ver "[Diseño](tisty:doc/ab12-0001)" y [Construir](tisty:task/01ABC)';

const noted = (body: string) =>
  ({
    id: "01A",
    title: "write the report",
    status: "open",
    log: [{ id: "1", body, at: "2026-10-18 09:00:00", tz: "America/Santiago" }],
  }) as unknown as Task;

describe("a journal note that links a document and a task", () => {
  beforeEach(() => {
    drawing.mockReset();
  });

  it("reads the titles, never the Markdown, while the core has not drawn it", () => {
    drawing.mockReturnValue(new Promise(() => {}));
    const { container } = render(<History task={noted(`${NOTE} falla`)} />);

    expect(container.textContent).toContain('Ver "Diseño" y Construir');
    expect(container.textContent).not.toContain("](tisty:");
  });

  it("reads a link with parentheses in its address or a title as its words", () => {
    drawing.mockReturnValue(new Promise(() => {}));
    const { container } = render(
      <History task={noted('Ver [a](https://x.org/A_(b)) y [c](tisty:doc/ab12-0001 "d") fin')} />,
    );

    expect(container.textContent).toContain("Ver a y c fin");
  });

  it("reads the titles, never the Markdown, when the core fails to draw it", async () => {
    drawing.mockImplementation(() => Promise.reject(new Error("no core")));
    const { container } = render(<History task={noted(`${NOTE} falla`)} />);

    await waitFor(() => expect(drawing).toHaveBeenCalled());
    await Promise.resolve();
    expect(container.textContent).toContain("Diseño");
    expect(container.textContent).toContain("Construir");
    expect(container.textContent).not.toContain("](tisty:");
  });

  it("opens the task from its link and the document from its own", async () => {
    drawing.mockResolvedValue(
      '<p>Ver <a href="tisty:doc/ab12-0001">Diseño</a> y <a href="tisty:task/01ABC">Construir</a></p>',
    );
    const onTask = vi.fn();
    const onDoc = vi.fn();
    render(<History task={noted(`${NOTE} ya`)} onTask={onTask} onDoc={onDoc} />);

    fireEvent.click(await screen.findByText("Construir"));
    expect(onTask).toHaveBeenCalledExactlyOnceWith("01ABC");
    expect(onDoc).not.toHaveBeenCalled();

    fireEvent.click(screen.getByText("Diseño"));
    expect(onDoc).toHaveBeenCalledExactlyOnceWith("ab12-0001");
    expect(onTask).toHaveBeenCalledTimes(1);
  });
});
