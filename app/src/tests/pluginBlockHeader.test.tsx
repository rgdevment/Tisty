import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { PluginBarItem } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import type { ItemNow } from "../api/plugins";

const pluginItems = vi.fn();
vi.mock("../api/plugins", () => ({
  pluginItems: () => pluginItems(),
  pluginItemsForget: () => Promise.resolve(),
}));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    isMaximized: () => Promise.resolve(false),
    onResized: () => Promise.resolve(() => {}),
    startDragging: vi.fn(),
  }),
}));

import { t } from "../locales";
import BlockHeader, { type Pressed } from "../plugins/BlockHeader";
import { readItems } from "../plugins/items";

const bar = (id: string, title: string, more: Partial<PluginBarItem> = {}): PluginBarItem => ({
  id,
  title,
  where: "block",
  command: id,
  ...more,
});
const words = (id: string, title: string): PluginBarItem => ({ id, title, where: "block" });

const plugin = (bars: PluginBarItem[], granted = ["ui.bars", "ui.blocks"]): OpenPlugin => ({
  id: "charts",
  name: "Charts",
  granted,
  contributes: { commands: [], views: [], bars, blocks: [] },
});

const said = (id: string, more: Partial<ItemNow>): ItemNow => ({
  plugin: "charts",
  kind: "bar",
  id,
  hidden: false,
  disabled: false,
  active: false,
  count: 0,
  ...more,
});

const say = (...items: ItemNow[]) => {
  pluginItems.mockResolvedValue(items);
  return act(() => readItems());
};

const onPress = vi.fn<Pressed>();

const header = (of: OpenPlugin, title = "Roadmap") => (
  <BlockHeader
    plugin={of}
    paper={{ id: "", file: "f.md", title, place: "Work" }}
    title="Chart"
    told={null}
    standing={null}
    onPress={onPress}
  />
);
const button = (name: string) => screen.getByRole("button", { name }) as HTMLButtonElement;
const under = () => document.querySelector("header small")?.textContent;
const names = () => screen.queryAllByRole("button").map((one) => one.getAttribute("aria-label"));

beforeEach(async () => {
  onPress.mockReset().mockResolvedValue(false);
  await say();
});
afterEach(() => cleanup());

describe("the header of a block's window", () => {
  it("fills {document} with the name of the document in its buttons and words", async () => {
    render(header(plugin([words("note", "In {document}"), bar("send", "Send {document} now")])));
    await say(said("note", { active: true }));
    expect(button("Send Roadmap now").textContent).toBe("Send Roadmap now");
    expect(under()).toBe("In Roadmap · Work · Charts");
    expect(screen.getByText("Chart · Roadmap")).toBeTruthy();
  });

  it("lets everything beside the title be cut short, so nothing runs under the window's buttons", () => {
    render(
      <BlockHeader
        plugin={plugin([bar("more", "More", { menu: true }), bar("send", "Send {document} now")])}
        paper={{ id: "", file: "f.md", title: "A long name ".repeat(20), place: "Work" }}
        title="Chart"
        told="Saved"
        standing="Not saved"
        onPress={onPress}
      />,
    );
    const buttons = screen.getAllByRole("button");
    const beside = buttons[0].parentElement;
    expect(beside?.className).toContain("max-w-[calc(100%-4.5rem)]");
    expect(beside?.className).toContain("min-w-0");
    for (const one of buttons) {
      expect(one.parentElement).toBe(beside);
      expect(one.className).toContain("min-w-0 shrink!");
    }
    for (const words of [...buttons[1].children, ...screen.getAllByRole("status")])
      expect(words.className).toContain("truncate");
  });

  it("writes a name with replacement signs as it is", async () => {
    render(
      header(plugin([words("note", "In {document}"), bar("send", "Send {document}")]), "A$&B"),
    );
    await say(said("note", { active: true }));
    expect(button("Send A$&B").textContent).toBe("Send A$&B");
    expect(under()).toContain("In A$&B");
  });

  it("calls a document with no title as Tisty does", () => {
    render(header(plugin([bar("send", "Send {document}")]), ""));
    expect(button(`Send ${t("untitledDoc")}`)).toBeTruthy();
    expect(screen.getByText(`Chart · ${t("untitledDoc")}`)).toBeTruthy();
  });

  it("shows words under the title only while they are active, and never as a button", async () => {
    render(header(plugin([words("draft", "Draft")])));
    expect(under()).toBe("Work · Charts");
    await say(said("draft", { active: true }));
    expect(under()).toBe("Draft · Work · Charts");
    await say(said("draft", { active: false }));
    expect(under()).toBe("Work · Charts");
    expect(names()).toEqual([]);
  });

  it("makes the last button declared the main one", () => {
    render(header(plugin([bar("a", "A"), bar("b", "B"), words("w", "Words")])));
    expect(button("B").className).not.toBe(button("A").className);
    const main = button("B").className;
    cleanup();
    render(header(plugin([bar("b", "B"), bar("a", "A")])));
    expect(button("A").className).toBe(main);
  });

  it("leaves a hidden button out and grays a disabled one with its reason", async () => {
    render(
      header(plugin([bar("gone", "Gone"), bar("off", "Off", { reason: "No board is open" })])),
    );
    expect(button("Off").title).toBe("Off");
    await say(said("gone", { hidden: true }), said("off", { disabled: true }));
    expect(names()).toEqual(["Off"]);
    expect(button("Off").disabled).toBe(true);
    expect(button("Off").title).toBe("No board is open");
  });

  it("says the count of a button and whether it is pressed", async () => {
    render(header(plugin([bar("list", "List"), bar("plain", "Plain")])));
    await say(said("list", { count: 1000, active: true }));
    expect(button("List 999+").getAttribute("aria-pressed")).toBe("true");
    expect(button("List 999+").textContent).toBe("List999+");
    expect(button("Plain").hasAttribute("aria-pressed")).toBe(false);
    expect(button("Plain").hasAttribute("aria-haspopup")).toBe(false);
    expect(button("Plain").hasAttribute("aria-expanded")).toBe(false);
  });

  it("has no buttons without ui.bars or without ui.blocks", () => {
    for (const granted of [["ui.blocks"], ["ui.bars"], ["ui.bars", "ui.commands"]]) {
      render(header(plugin([bar("send", "Send")], granted)));
      expect(names()).toEqual([]);
      cleanup();
    }
  });

  it("runs a button from where its left edge is", () => {
    render(header(plugin([bar("more", "More", { menu: true })])));
    button("More").getBoundingClientRect = () => ({ left: 137 }) as DOMRect;
    fireEvent.click(button("More"));
    expect(onPress).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ id: "more" }), 137);
  });

  it("says a button opens a menu and whether it is open", async () => {
    let close: (back: boolean) => void = () => {};
    onPress.mockReturnValue(new Promise((done) => (close = done)));
    render(header(plugin([bar("more", "More", { menu: true })])));
    const more = button("More");
    expect(more.getAttribute("aria-haspopup")).toBe("menu");
    expect(more.getAttribute("aria-expanded")).toBe("false");
    fireEvent.click(more);
    expect(more.getAttribute("aria-expanded")).toBe("true");
    await act(async () => close(false));
    expect(more.getAttribute("aria-expanded")).toBe("false");
  });

  it("opens a menu with the arrow down, and no other button", () => {
    render(header(plugin([bar("more", "More", { menu: true }), bar("send", "Send")])));
    fireEvent.keyDown(button("Send"), { key: "ArrowDown" });
    fireEvent.keyDown(button("More"), { key: "ArrowUp" });
    expect(onPress).not.toHaveBeenCalled();
    fireEvent.keyDown(button("More"), { key: "ArrowDown" });
    expect(onPress).toHaveBeenCalledTimes(1);
    expect(onPress.mock.calls[0][0].id).toBe("more");
  });

  it("gives the button the keys back only when the answer says so", async () => {
    for (const [back, focused] of [
      [true, true],
      [false, false],
    ]) {
      onPress.mockResolvedValue(back);
      render(header(plugin([bar("more", "More", { menu: true })])));
      await act(async () => {
        fireEvent.click(button("More"));
      });
      expect(document.activeElement === button("More")).toBe(focused);
      cleanup();
    }
  });

  it("does not open again a menu that the same press closed", async () => {
    let close: (back: boolean) => void = () => {};
    onPress.mockReturnValue(new Promise((done) => (close = done)));
    render(header(plugin([bar("more", "More", { menu: true })])));
    fireEvent.click(button("More"));
    fireEvent.pointerDown(button("More"));
    await act(async () => close(false));
    fireEvent.click(button("More"), { detail: 1 });
    expect(onPress).toHaveBeenCalledTimes(1);
    fireEvent.pointerDown(button("More"));
    fireEvent.click(button("More"), { detail: 1 });
    expect(onPress).toHaveBeenCalledTimes(2);
  });

  it("opens with a key after a press on its open menu was let go elsewhere", async () => {
    let close: (back: boolean) => void = () => {};
    onPress.mockReturnValue(new Promise((done) => (close = done)));
    render(header(plugin([bar("more", "More", { menu: true })])));
    fireEvent.click(button("More"), { detail: 1 });
    fireEvent.pointerDown(button("More"));
    await act(async () => close(false));
    fireEvent.click(button("More"), { detail: 0 });
    expect(onPress).toHaveBeenCalledTimes(2);
  });

  it("opens again a menu whose page never said it closed", () => {
    onPress.mockReturnValue(new Promise(() => {}));
    render(header(plugin([bar("more", "More", { menu: true })])));
    for (const times of [1, 1, 2]) {
      fireEvent.pointerDown(button("More"));
      fireEvent.click(button("More"), { detail: 1 });
      expect(onPress).toHaveBeenCalledTimes(times);
    }
  });

  it("runs the button that names the document with the keys to save, unless it is disabled", async () => {
    const reason = "Nothing new";
    render(header(plugin([bar("save", "Save in {document}", { reason }), bar("more", "More")])));
    fireEvent.keyDown(document.body, { key: "s", code: "KeyS" });
    expect(onPress).not.toHaveBeenCalled();
    fireEvent.keyDown(document.body, { key: "s", code: "KeyS", ctrlKey: true });
    expect(onPress).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ id: "save" }), 0);
    await say(said("save", { disabled: true }));
    fireEvent.keyDown(document.body, { key: "s", code: "KeyS", ctrlKey: true });
    expect(onPress).toHaveBeenCalledTimes(1);
  });
});
