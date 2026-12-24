import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { BlockShowing } from "../api/app";
import type { OpenPlugin } from "../api/pluginOpened";
import { fill, t } from "../locales";
import BlockWindow from "../plugins/BlockWindow";
import { BridgeRefusal } from "../plugins/bridge";
import { mountPlugin } from "../plugins/frame";
import { COMMAND_METHOD } from "../plugins/host";
import {
  mounts,
  plugin,
  pluginBlock,
  pluginFailed,
  pluginItems,
  pluginItemsForget,
  pluginSave,
  pluginWorked,
  reset,
  tells,
} from "./blockWindowStubs";

vi.mock("../api/plugins", async () => (await import("./blockWindowStubs")).apiPlugins);
vi.mock("../api/events", async (original) =>
  (await import("./blockWindowStubs")).apiEvents(await original()),
);
vi.mock("@tauri-apps/api/window", async () => (await import("./blockWindowStubs")).tauriWindow);
vi.mock("../plugins/frame", async (original) =>
  (await import("./blockWindowStubs")).pluginFrame(await original()),
);

beforeEach(reset);
afterEach(() => cleanup());

describe("the header of a block's window", () => {
  const declared = (): OpenPlugin => {
    const one = plugin(["ui.blocks", "ui.bars", "ui.save", "ui.copy"], "window.html");
    return {
      ...one,
      contributes: {
        ...one.contributes,
        bars: [
          { id: "more", title: "More", where: "block", command: "list", menu: true },
          { id: "send", title: "Send {document}", where: "block", command: "send" },
        ],
      },
    };
  };
  const shown = (): BlockShowing => ({
    kind: "block",
    paper: { id: "", file: "f.md", title: "Secret plan", place: "" },
    source: "one",
    language: "chart",
    window: "window.html",
    plugin: declared(),
    asks: false,
  });
  const methods = () => mounts[0].wiring.methods;
  const press = () => mounts[0].wiring.onActed?.();
  const clicked = async (name: string) =>
    act(async () => screen.getByRole("button", { name }).click());
  const send = () => clicked("Send Secret plan");
  const held = () => {
    let done: (value: unknown) => void = () => {};
    let fail: (error: unknown) => void = () => {};
    mounts[0].call.mockReturnValue(
      new Promise((yes, no) => {
        done = yes;
        fail = no;
      }),
    );
    return {
      done: (value: unknown) => act(async () => done(value)),
      fail: (error: unknown) => act(async () => fail(error)),
    };
  };
  const asked = { name: "a", kind: "txt", text: "x" };

  it("sends the command of a button to the frame of its window, and never the name of the document", async () => {
    render(<BlockWindow shown={shown()} />);
    await send();
    expect(mounts[0].call.mock.calls).toStrictEqual([[COMMAND_METHOD, { command: "send" }]]);
    expect(pluginWorked).toHaveBeenCalledWith("charts");
  });

  it("sends a menu button where it is, and waits as long as its menu stays open", async () => {
    render(<BlockWindow shown={shown()} />);
    const menu = screen.getByRole("button", { name: "More" });
    menu.getBoundingClientRect = () => ({ left: 212 }) as DOMRect;
    const answer = held();
    await clicked("More");
    expect(mounts[0].call.mock.calls).toStrictEqual([
      [COMMAND_METHOD, { command: "list", left: 212 }, 3_600_000],
    ]);
    expect(menu.getAttribute("aria-expanded")).toBe("true");
    expect(document.activeElement).not.toBe(menu);
    await answer.done({ back: true });
    expect(menu.getAttribute("aria-expanded")).toBe("false");
    expect(document.activeElement).toBe(menu);
  });

  it.each([null, {}, { back: false }, { back: "true" }, { back: true, later: 1 }])(
    "takes the keys back only when the menu says so: %j",
    async (said) => {
      render(<BlockWindow shown={shown()} />);
      const menu = screen.getByRole("button", { name: "More" });
      const answer = held();
      await clicked("More");
      await answer.done(said);
      expect(menu.getAttribute("aria-expanded")).toBe("false");
      expect(document.activeElement === menu).toBe(said !== null && said.back === true);
    },
  );

  it("lets the plugin save while a command runs, with no press in its frame", async () => {
    render(<BlockWindow shown={shown()} />);
    const command = held();
    await send();
    expect(mounts[0].wiring.acting()).toBe(true);
    await act(async () => {
      await methods()["ui.save"].run(asked);
      await methods()["ui.save"].run(asked);
    });
    expect(pluginSave).toHaveBeenCalledTimes(2);
    await command.done(null);
  });

  it("lets the plugin save no more once the command ended", async () => {
    render(<BlockWindow shown={shown()} />);
    const command = held();
    await send();
    await act(async () => {
      await methods()["ui.save"].run(asked);
    });
    await command.done(null);
    await expect(methods()["ui.save"].run(asked)).rejects.toMatchObject({ code: "denied" });
    expect(pluginSave).toHaveBeenCalledTimes(1);
  });

  it("says the plugin did not answer when a command fails", async () => {
    render(<BlockWindow shown={shown()} />);
    mounts[0].call.mockRejectedValueOnce(new BridgeRefusal("timeout"));
    await send();
    expect(screen.getByRole("alert").textContent).toBe(fill("pluginNoAnswer", "Charts"));
    expect(pluginFailed).toHaveBeenCalledWith("charts", "silent");
  });

  it("says nothing of saving until the page says something, then whether it is saved", async () => {
    let finish: (says: null) => void = () => {};
    render(<BlockWindow shown={{ ...shown(), plugin: plugin(["ui.blocks"], "window.html") }} />);
    const words = () => [t("saving"), t("pluginBlockUnsaved"), t("pluginBlockSaved")];
    const standing = () => words().filter((one) => screen.queryByText(one) !== null);
    expect(standing()).toEqual([]);

    await act(async () => {
      await methods()["block.hold"].run({ source: "two" });
    });
    expect(standing()).toEqual([t("pluginBlockUnsaved")]);

    pluginBlock.mockReturnValueOnce(new Promise<null>((done) => (finish = done)));
    let written: Promise<unknown> = Promise.resolve();
    await act(async () => {
      written = methods()["block.update"].run({ source: "two" });
    });
    expect(standing()).toEqual([t("saving")]);
    await act(async () => {
      finish(null);
      await written;
    });
    await act(async () => {
      await methods()["block.hold"].run({ source: null });
    });
    expect(standing()).toEqual([t("pluginBlockSaved")]);
  });

  it("says an image was saved, and takes it back when the person writes again", async () => {
    render(<BlockWindow shown={shown()} />);
    press();
    await act(async () => {
      await methods()["ui.save"].run({
        name: "a",
        kind: "svg",
        text: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 4 4"><rect/></svg>',
      });
    });
    expect(screen.getByText("Image saved")).toBeTruthy();
    await act(async () => {
      await methods()["block.hold"].run({ source: "two" });
    });
    expect(screen.queryByText("Image saved")).toBeNull();
  });

  it("says nothing was saved when the person gave up saving", async () => {
    pluginSave.mockResolvedValue({ answer: "cancelled" });
    render(<BlockWindow shown={shown()} />);
    press();
    await act(async () => {
      await methods()["ui.save"].run(asked);
    });
    expect(screen.queryByText("File saved")).toBeNull();
  });

  it("holds the clock of the page while the person chooses where to save", async () => {
    render(<BlockWindow shown={shown()} />);
    press();
    const waiting = vi.fn((work: Promise<unknown>) => work);
    await act(async () => {
      await methods()["ui.save"].run(asked, undefined, waiting);
    });
    expect(waiting).toHaveBeenCalledOnce();
    press();
    await act(async () => {
      await methods()["ui.copy"].run({ text: "x" }, undefined, waiting);
    });
    expect(waiting).toHaveBeenCalledOnce();
  });

  it("never says saved of what a page that stopped had not written", async () => {
    render(<BlockWindow shown={shown()} />);
    await act(async () => {
      await methods()["block.hold"].run({ source: "two" });
    });
    await act(async () => mounts[mounts.length - 1].wiring.onStopped?.());
    expect(screen.queryByText(t("pluginBlockUnsaved"))).toBeNull();
    expect(screen.queryByText(t("pluginBlockSaved"))).toBeNull();
  });

  it("says the text was copied, until another command runs", async () => {
    render(<BlockWindow shown={shown()} />);
    press();
    await act(async () => {
      await methods()["ui.copy"].run({ text: "x" });
    });
    expect(screen.getByText("Text copied")).toBeTruthy();
    await send();
    expect(screen.queryByText("Text copied")).toBeNull();
  });

  it("forgets what its entries were changed to before it mounts the frame", () => {
    vi.mocked(mountPlugin).mockClear();
    render(<BlockWindow shown={shown()} />);
    expect(pluginItemsForget).toHaveBeenCalledExactlyOnceWith("charts");
    expect(pluginItemsForget.mock.invocationCallOrder[0]).toBeLessThan(
      vi.mocked(mountPlugin).mock.invocationCallOrder[0],
    );
  });

  it("reads its entries again when Tisty says they changed", async () => {
    render(<BlockWindow shown={shown()} />);
    await act(async () => {});
    pluginItems.mockResolvedValue([
      {
        plugin: "charts",
        kind: "bar",
        id: "send",
        hidden: true,
        disabled: false,
        active: false,
        count: 0,
      },
    ]);
    await act(async () => tells("pluginItems"));
    expect(screen.queryByRole("button", { name: "Send Secret plan" })).toBeNull();
  });
});
