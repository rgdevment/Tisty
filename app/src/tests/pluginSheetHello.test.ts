import type { SheetChangedArgs } from "tisty-api";
import { afterEach, describe, expect, it, vi } from "vitest";
import { mountPlugin } from "../plugins/frame";

const wiring = () => ({ methods: {}, grants: new Map() });

afterEach(() => {
  document.body.replaceChildren();
});

const hello = (sheet?: SheetChangedArgs) => {
  const into = document.createElement("div");
  document.body.append(into);
  const plugin = mountPlugin(into, { id: "abc", page: "sheet", sheet }, wiring());
  const post = vi
    .spyOn(plugin.frame.contentWindow as Window, "postMessage")
    .mockImplementation(() => {});
  plugin.frame.dispatchEvent(new Event("load"));
  return post.mock.calls[0][0] as { kind: string; sheet?: SheetChangedArgs };
};

describe("the hello of a plugin's sheet", () => {
  it("carries what the sheet is told", () => {
    const sheet: SheetChangedArgs = {
      doc: "d-1",
      title: "Monday",
      pageOfTitle: "Diary",
      today: "2026-12-21",
      writable: false,
    };

    const message = hello(sheet);

    expect(message.kind).toBe("hello");
    expect(message.sheet).toEqual(sheet);
  });

  it("leaves it out for any other page", () => {
    expect("sheet" in hello()).toBe(false);
  });
});
