import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createRef } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { List } from "../core";
import { t } from "../locales";
import CaptureField, { type CaptureHandle } from "../ui/CaptureField";

const read = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (name: string, args: Record<string, unknown>) => {
    if (name === "read") return read(args);
    return Promise.resolve(null);
  },
}));

const seen = (title: string, dated: boolean) => ({
  title,
  tags: [],
  spans: dated ? [{ from: 12, to: 18, mark: "date", certainty: "sure" }] : [],
  offers: [],
  date: dated
    ? { at: "2026-08-12T10:00:00", tz: "America/Santiago", floating: true, has_time: false }
    : undefined,
});

const show = () =>
  render(
    <CaptureField
      invite="Add a task"
      lists={[] as List[]}
      tags={[]}
      onCapture={() => Promise.resolve(undefined as never)}
      onError={() => {}}
    />,
  );

describe("what the capture field teaches", () => {
  beforeEach(() => read.mockResolvedValue(seen("m", false)));
  afterEach(() => vi.useRealTimers());

  it("keeps quiet until something is typed", () => {
    show();

    expect(screen.queryByText("every tuesday")).toBeNull();
    expect(screen.queryByText("tag")).toBeNull();
  });

  it("names the cadence among the things you can write", async () => {
    show();
    await userEvent.type(screen.getByRole("textbox"), "m");

    expect(screen.getByText("every tuesday")).toBeTruthy();
  });

  it("still names the marks it always did", async () => {
    show();
    await userEvent.type(screen.getByRole("textbox"), "m");

    expect(screen.getByText("tag")).toBeTruthy();
    expect(screen.getByText("list")).toBeTruthy();
    expect(screen.getByText("priority")).toBeTruthy();
  });

  it("does not vanish the moment something is understood", async () => {
    vi.setSystemTime(new Date("2026-08-11T09:00:00"));
    read.mockResolvedValue(seen("meeting", true));
    show();

    await userEvent.type(screen.getByRole("textbox"), "meeting tomorrow");
    await screen.findAllByRole("button", { name: /tomorrow/i }, { timeout: 2000 });

    expect(screen.getByText("every tuesday")).toBeTruthy();
  });
});

describe("a sentence handed to the capture field", () => {
  afterEach(() => vi.useRealTimers());

  it("is written there with the caret on it, over what was typed and taken off", async () => {
    vi.setSystemTime(new Date("2026-08-11T09:00:00"));
    read.mockResolvedValue(seen("meeting", true));
    const field = createRef<CaptureHandle>();
    const captured = vi.fn(() => Promise.resolve(undefined as never));
    render(
      <CaptureField
        ref={field}
        invite="Add a task"
        lists={[] as List[]}
        tags={[]}
        onCapture={captured}
        onError={() => {}}
      />,
    );
    const box = screen.getByRole<HTMLInputElement>("textbox");
    await userEvent.type(box, "meeting tomorrow");
    await userEvent.click(
      await screen.findByRole(
        "button",
        { name: new RegExp(`^${t("remove")} `) },
        { timeout: 2000 },
      ),
    );
    box.blur();

    act(() => field.current?.write("buy bread tomorrow at 10"));

    expect(box.value).toBe("buy bread tomorrow at 10");
    expect(document.activeElement).toBe(box);

    await userEvent.keyboard("{Enter}");

    expect(captured.mock.calls).toStrictEqual([["buy bread tomorrow at 10", {}]]);
  });
});

describe("the / menu on a fresh install", () => {
  it("says how a list is made when there are none", async () => {
    const { default: SlashMenu } = await import("../ui/SlashMenu");
    render(
      <SlashMenu
        from="list"
        query=""
        lists={[]}
        tags={[]}
        onDate={() => {}}
        onInsert={() => {}}
        onClose={() => {}}
      />,
    );

    expect(screen.getByRole("status").textContent).toMatch(/No lists yet/i);
  });

  it("says the same for tags", async () => {
    const { default: SlashMenu } = await import("../ui/SlashMenu");
    render(
      <SlashMenu
        from="tag"
        query=""
        lists={[]}
        tags={[]}
        onDate={() => {}}
        onInsert={() => {}}
        onClose={() => {}}
      />,
    );

    expect(screen.getByRole("status").textContent).toMatch(/No tags yet/i);
  });

  it("stays out of the way when the query matches no field", async () => {
    const { default: SlashMenu } = await import("../ui/SlashMenu");
    const { container } = render(
      <SlashMenu
        from={null}
        query="zzzz"
        lists={[]}
        tags={[]}
        onDate={() => {}}
        onInsert={() => {}}
        onClose={() => {}}
      />,
    );

    expect(container.firstChild).toBeNull();
  });
});
