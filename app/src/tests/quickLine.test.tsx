import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { DateSpec } from "../core";
import { whenLabel } from "../format";
import { adopt, fill, t } from "../locales";
import QuickLine from "../ui/QuickLine";

const ipc = vi.hoisted(() => ({
  invoke: vi.fn(),
  emit: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: unknown) => ipc.invoke(cmd, args),
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: () => Promise.resolve(() => {}),
  emit: (name: string) => ipc.emit(name),
}));

const at = (day: string, has_time = true): DateSpec => ({
  at: `${day} 15:00:00`,
  tz: "America/Santiago",
  floating: false,
  has_time,
});

const parsed = (more: Record<string, unknown> = {}) => ({
  title: "Call Ana",
  tags: [],
  spans: [],
  ...more,
});

const answer = (
  seen: Record<string, unknown>,
  sent: () => Promise<unknown> = () => Promise.resolve({}),
) => {
  ipc.invoke.mockImplementation((cmd: string) => {
    if (cmd === "read") return Promise.resolve(seen);
    if (cmd === "capture") return sent();
    return Promise.resolve(null);
  });
};

const field = () => screen.getByRole("textbox", { name: t("quickLineLabel") }) as HTMLInputElement;
const type = (text: string) => fireEvent.change(field(), { target: { value: text } });
const press = (key: string) => fireEvent.keyDown(field(), { key });
const enter = () => fireEvent.submit(field().closest("form") as HTMLFormElement);
const captures = () => ipc.invoke.mock.calls.filter(([cmd]) => cmd === "capture");

beforeEach(() => {
  adopt("en");
  ipc.invoke.mockReset();
  ipc.emit.mockReset();
  answer(parsed());
  render(<QuickLine />);
});

describe("the quick line preview", () => {
  it("shows the day and the time once the typing settles", async () => {
    const when = at("2026-06-11");
    answer(parsed({ date: when }));

    type("call Ana tomorrow 3pm");

    expect(await screen.findByText(whenLabel(when))).toBeTruthy();
    expect(screen.getByText("Call Ana")).toBeTruthy();
    expect(ipc.invoke).toHaveBeenCalledWith(
      "read",
      expect.objectContaining({ text: "call Ana tomorrow 3pm" }),
    );
  });

  it("shows the deadline as due", async () => {
    const deadline = at("2026-06-20", false);
    answer(parsed({ deadline }));

    type("call Ana by friday");

    expect(await screen.findByText(fill("quickLineDue", whenLabel(deadline)))).toBeTruthy();
  });

  it("shows nothing when the line has no date", async () => {
    type("call Ana");
    await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("read", expect.anything()));
    await act(async () => {});

    expect(screen.queryByText("Call Ana")).toBeNull();
  });

  it("drops the preview when the line is emptied", async () => {
    const when = at("2026-06-11");
    answer(parsed({ date: when }));
    type("call Ana tomorrow");
    await screen.findByText(whenLabel(when));

    type("");

    await waitFor(() => expect(screen.queryByText(whenLabel(when))).toBeNull());
  });
});

describe("sending the quick line", () => {
  it("captures what was typed, announces it and clears the field", async () => {
    type("buy milk");

    enter();

    await waitFor(() => expect(ipc.emit).toHaveBeenCalledWith("captured"));
    expect(captures()).toHaveLength(1);
    expect(captures()[0][1]).toEqual(expect.objectContaining({ text: "buy milk" }));
    await waitFor(() => expect(field().value).toBe(""));
  });

  it("does nothing on an empty or blank line", () => {
    enter();
    type("   ");
    enter();

    expect(captures()).toHaveLength(0);
    expect(ipc.emit).not.toHaveBeenCalled();
  });

  it("sends once when Enter is pressed twice while sending", async () => {
    let done: () => void = () => {};
    answer(parsed(), () => new Promise((resolve) => (done = () => resolve({}))));
    type("buy milk");

    enter();
    enter();
    done();

    await waitFor(() => expect(ipc.emit).toHaveBeenCalledTimes(1));
    expect(captures()).toHaveLength(1);
  });

  it("keeps the text and shows the error when it fails", async () => {
    answer(parsed(), () => Promise.reject(new Error("disk full")));
    type("buy milk");

    enter();

    expect((await screen.findByRole("alert")).textContent).toBeTruthy();
    expect(field().value).toBe("buy milk");
    expect(ipc.emit).not.toHaveBeenCalled();
  });

  it("lets the line be sent again after a failure", async () => {
    answer(parsed(), () => Promise.reject(new Error("disk full")));
    type("buy milk");
    enter();
    await screen.findByRole("alert");

    answer(parsed());
    enter();

    await waitFor(() => expect(ipc.emit).toHaveBeenCalledWith("captured"));
  });
});

describe("Escape in the quick line", () => {
  it("clears the text and stops there", () => {
    const outer = vi.fn();
    document.addEventListener("keydown", outer);
    type("buy milk");

    press("Escape");
    document.removeEventListener("keydown", outer);

    expect(field().value).toBe("");
    expect(outer).not.toHaveBeenCalled();
  });

  it("lets Escape through when there is nothing to clear", () => {
    const outer = vi.fn();
    document.addEventListener("keydown", outer);

    press("Escape");
    document.removeEventListener("keydown", outer);

    expect(outer).toHaveBeenCalledTimes(1);
  });
});
