import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Asker } from "../closing";
import { adopt } from "../locales";
import Closing from "../ui/Closing";
import GoingWith from "../ui/GoingWith";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return Promise.resolve(null);
  },
}));

const going = vi.hoisted(() => ({ ask: null as Asker | null }));

vi.mock("../closing", () => ({
  askWith: (one: Asker | null) => {
    going.ask = one;
  },
}));

beforeEach(() => {
  ipc.calls = [];
  adopt("en");
});

const sent = () => ipc.calls.filter((one) => one.cmd === "close_window");

describe("the closing question", () => {
  it.each([
    ["en", "Close the window, or quit Tisty?"],
    ["es", "¿Cerrar la ventana, o salir de Tisty?"],
    ["fr", "Fermer la fenêtre ou quitter Tisty\u202f?"],
  ])("asks in %s whether to close or quit", (lang, title) => {
    adopt(lang);
    render(<Closing onDismiss={() => {}} onError={() => {}} />);

    expect(screen.getByRole("dialog", { name: title })).toBeTruthy();
  });

  it("hides the window and remembers when told to", async () => {
    render(<Closing onDismiss={() => {}} onError={() => {}} />);

    await userEvent.click(screen.getByRole("button", { name: /leave it in the tray/i }));

    await waitFor(() => expect(sent().length).toBe(1));
    expect(sent()[0].args).toMatchObject({ how: "hide", remember: true });
  });

  it("quits without remembering when the box is cleared", async () => {
    render(<Closing onDismiss={() => {}} onError={() => {}} />);

    await userEvent.click(screen.getByRole("checkbox"));
    await userEvent.click(screen.getByRole("button", { name: /quit tisty/i }));

    await waitFor(() => expect(sent().length).toBe(1));
    expect(sent()[0].args).toMatchObject({ how: "quit", remember: false });
  });

  it("decides nothing when it is dismissed", async () => {
    const dismissed = vi.fn();
    render(<Closing onDismiss={dismissed} onError={() => {}} />);

    await userEvent.click(screen.getByRole("button", { name: /stay open/i }));

    expect(dismissed).toHaveBeenCalled();
    expect(sent().length).toBe(0);
  });

  it("is a dialog, and Escape backs out of it", async () => {
    const dismissed = vi.fn();
    render(<Closing onDismiss={dismissed} onError={() => {}} />);

    expect(screen.getByRole("dialog").getAttribute("aria-modal")).toBe("true");
    await userEvent.keyboard("{Escape}");

    expect(dismissed).toHaveBeenCalled();
    expect(sent().length).toBe(0);
  });
});

describe("the question about a task's documents", () => {
  it("is titled after the document, not after the window", () => {
    render(<GoingWith />);

    act(() => {
      void going.ask?.([{ task: "01A", file: "d-1", title: "Notes" }]);
    });

    expect(screen.getByRole("dialog", { name: "Its document" })).toBeTruthy();
  });
});
