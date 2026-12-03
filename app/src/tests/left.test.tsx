import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Trace } from "../core";
import Left from "../ui/Left";

const ipc = vi.hoisted(() => ({
  left: [] as Trace[],
  opened: [] as string[],
  shown: [] as string[],
  sent: [] as { name: string; args: Record<string, unknown> }[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (name: string, args: { path?: string; url?: string }) => {
    ipc.sent.push({ name, args });
    if (name === "task_refer") return Promise.resolve();
    if (name === "revealed") {
      ipc.shown.push(args.path ?? "");
      return Promise.resolve();
    }
    if (name === "open_link") {
      ipc.opened.push(args.url ?? "");
      return Promise.resolve();
    }
    return Promise.resolve(ipc.left);
  },
}));

const shown = async (left: Trace[]) => {
  ipc.left = left;
  const opened = vi.fn();
  render(<Left task="01A" onDoc={opened} heading={<h3>What it left</h3>} />);
  if (left.length) await screen.findByRole("list");
  return opened;
};

beforeEach(() => {
  ipc.left = [];
  ipc.opened = [];
  ipc.shown = [];
  ipc.sent = [];
});

describe("what a closed task left behind", () => {
  it("shows nothing at all, heading included, when it left nothing", async () => {
    ipc.left = [];
    const { container } = render(<Left task="01A" heading={<h3>What it left</h3>} />);

    await Promise.resolve();
    expect(container.textContent).toBe("");
  });

  it("says a document is put away, because the tree no longer shows it", async () => {
    await shown([
      { kind: "doc", target: "tisty:doc/01D", label: "Certificates and signing", away: true },
    ]);

    expect(screen.getByText("Certificates and signing")).toBeTruthy();
    expect(screen.getByText(/put away/i)).toBeTruthy();
  });

  it("marks a document that is no longer there and refuses to open it", async () => {
    const user = userEvent.setup();
    const opened = await shown([{ kind: "doc", target: "tisty:doc/01D", gone: true }]);

    expect(screen.getByText(/no longer there/i)).toBeTruthy();
    await user.click(screen.getByRole("button"));
    expect(opened).not.toHaveBeenCalled();
  });

  it("opens a living document by its id, not by its path", async () => {
    const user = userEvent.setup();
    const opened = await shown([
      { kind: "doc", target: "tisty:doc/01D", label: "Release notes 0.3.0" },
    ]);

    await user.click(screen.getByRole("button"));

    expect(opened).toHaveBeenCalledWith("01D");
  });

  it("weighs an attachment and names it by its file, not its path", async () => {
    await shown([{ kind: "file", target: "attachments/ab/tisty-0.3.0.msix", bytes: 84_000_000 }]);

    expect(screen.getByText("tisty-0.3.0.msix")).toBeTruthy();
    expect(screen.getByText(/84/)).toBeTruthy();
  });

  it("says an attachment is gone rather than weighing nothing", async () => {
    await shown([{ kind: "file", target: "attachments/ab/old.png", gone: true }]);

    expect(screen.getByText(/no longer there/i)).toBeTruthy();
  });

  it("shortens a link to where it goes", async () => {
    await shown([{ kind: "link", target: "https://gl.example/mr/7" }]);

    expect(screen.getByText("gl.example/mr/7")).toBeTruthy();
  });

  it("opens a link rather than showing it as a dead button", async () => {
    const user = userEvent.setup();
    await shown([{ kind: "link", target: "https://gl.example/mr/7" }]);

    await user.click(screen.getByRole("button"));

    expect(ipc.opened).toEqual(["https://gl.example/mr/7"]);
  });

  it("shows an attachment in the file manager", async () => {
    const user = userEvent.setup();
    await shown([{ kind: "file", target: "attachments/ab/note.png", bytes: 12 }]);

    await user.click(screen.getByRole("button"));

    expect(ipc.shown).toEqual(["attachments/ab/note.png"]);
  });

  it("refuses to open an attachment that is no longer there", async () => {
    const user = userEvent.setup();
    await shown([{ kind: "file", target: "attachments/ab/old.png", gone: true }]);

    await user.click(screen.getByRole("button"));

    expect(ipc.shown).toEqual([]);
  });

  it("leaves a named reference as the name it was written with", async () => {
    await shown([{ kind: "named", target: "CUSLEG-3465" }]);

    expect(screen.getByText("CUSLEG-3465")).toBeTruthy();
  });

  it("opens a task reference in place by its id", async () => {
    const user = userEvent.setup();
    const onTask = vi.fn();
    ipc.left = [{ kind: "task", target: "tisty:task/01T#top", label: "Review the contract" }];
    render(<Left task="01A" onTask={onTask} />);
    await screen.findByRole("list");

    await user.click(screen.getByRole("button"));

    expect(onTask).toHaveBeenCalledWith("01T");
  });

  it("refuses to open a task that is no longer there", async () => {
    const user = userEvent.setup();
    const onTask = vi.fn();
    ipc.left = [{ kind: "task", target: "tisty:task/01T", gone: true }];
    render(<Left task="01A" onTask={onTask} />);
    await screen.findByRole("list");

    await user.click(screen.getByRole("button"));

    expect(onTask).not.toHaveBeenCalled();
  });
});

describe("adding a reference to a task that is still open", () => {
  it("shows the heading and the add button even when nothing is referenced yet", async () => {
    ipc.left = [];
    render(<Left task="01A" refers heading={<h3>What it left</h3>} />);

    expect(await screen.findByRole("button", { name: /add a reference/i })).toBeTruthy();
    expect(screen.getByText("What it left")).toBeTruthy();
    expect(screen.queryByRole("list")).toBeNull();
  });

  it("does not offer to add a reference unless it is asked to", async () => {
    ipc.left = [{ kind: "link", target: "https://gl.example/mr/7" }];
    render(<Left task="01A" />);
    await screen.findByRole("list");

    expect(screen.queryByRole("button", { name: /add a reference/i })).toBeNull();
  });

  it("sends a web link with its title and asks for the list again", async () => {
    const user = userEvent.setup();
    ipc.left = [];
    render(<Left task="01A" refers />);
    await user.click(await screen.findByRole("button", { name: /add a reference/i }));

    await user.type(screen.getByLabelText(/web address/i), "https://gl.example/mr/7");
    await user.type(screen.getByPlaceholderText(/title/i), "MR 7");
    const asked = ipc.sent.filter((one) => one.name === "task_left").length;
    await user.click(screen.getByRole("button", { name: "Add" }));

    await vi.waitFor(() =>
      expect(ipc.sent.filter((one) => one.name === "task_left").length).toBeGreaterThan(asked),
    );
    expect(ipc.sent.filter((one) => one.name === "task_refer")).toEqual([
      {
        name: "task_refer",
        args: { id: "01A", target: "https://gl.example/mr/7", label: "MR 7" },
      },
    ]);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("does not send an address that is not a web link", async () => {
    const user = userEvent.setup();
    render(<Left task="01A" refers />);
    await user.click(await screen.findByRole("button", { name: /add a reference/i }));

    await user.type(screen.getByLabelText(/web address/i), "not a link");

    expect(screen.getByRole("button", { name: "Add" }).hasAttribute("disabled")).toBe(true);
    expect(ipc.sent.filter((one) => one.name === "task_refer")).toEqual([]);
  });
});
