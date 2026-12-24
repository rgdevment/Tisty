import { afterEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";
import { mountPlugin } from "../plugins/frame";

const wiring = () => ({ methods: {}, grants: new Map() });
const stops: (() => void)[] = [];
const flush = () => new Promise<void>((done) => setTimeout(done, 0));

afterEach(() => {
  for (const stop of stops.splice(0)) stop();
  document.body.replaceChildren();
  document.documentElement.removeAttribute("data-theme");
  document.documentElement.removeAttribute("style");
  adopt("en");
});

function mounted(near?: string) {
  const into = document.createElement("div");
  document.body.append(into);
  const plugin = mountPlugin(into, { id: "abc", page: "view", near }, wiring());
  stops.push(plugin.stop);
  const post = vi
    .spyOn(plugin.frame.contentWindow as Window, "postMessage")
    .mockImplementation(() => {});
  const bridge = vi.spyOn(plugin.bridge, "call").mockResolvedValue(null);
  return { plugin, post, bridge };
}

describe("mountPlugin look", () => {
  it("sends the look in the hello", () => {
    document.documentElement.dataset.theme = "dark";
    document.documentElement.style.setProperty("--tisty-bg", "#222");
    const { plugin, post } = mounted();
    plugin.frame.dispatchEvent(new Event("load"));
    const [message] = post.mock.calls[0] as unknown as [
      { kind: string; look: { dark: boolean; language: string; theme: Record<string, string> } },
    ];
    expect(message.kind).toBe("hello");
    expect(message.look.dark).toBe(true);
    expect(message.look.theme.bg).toBe("#222");
    expect(message.look.language).toBe("en");
  });

  it("wears on the frame the scheme of the look, and keeps to it when it changes", async () => {
    document.documentElement.dataset.theme = "dark";
    const { plugin } = mounted();
    expect(plugin.frame.style.colorScheme).toBe("dark");

    document.documentElement.dataset.theme = "light";
    await flush();
    expect(plugin.frame.style.colorScheme).toBe("light");
  });

  it("sends the size of the words in the hello", () => {
    document.documentElement.style.fontSize = "16px";
    const { plugin, post } = mounted();
    plugin.frame.dispatchEvent(new Event("load"));
    const [message] = post.mock.calls[0] as unknown as [{ look: { size: number } }];
    expect(message.look.size).toBe(16);
  });

  it("sends the hues, urgent and lift in the hello", () => {
    document.documentElement.style.setProperty("--tisty-hue-blue", "#00f");
    document.documentElement.style.setProperty("--tisty-urgent", "#f00");
    document.documentElement.style.setProperty("--tisty-lift", "0 1px #000");
    const { plugin, post } = mounted();
    plugin.frame.dispatchEvent(new Event("load"));
    const [message] = post.mock.calls[0] as unknown as [
      { look: { hues: Record<string, string>; urgent: string; lift: string } },
    ];
    expect(message.look.hues.blue).toBe("#00f");
    expect(message.look.urgent).toBe("#f00");
    expect(message.look.lift).toBe("0 1px #000");
  });

  it("puts near in the hello when given", () => {
    const { plugin, post } = mounted("task-1");
    plugin.frame.dispatchEvent(new Event("load"));
    const [message] = post.mock.calls[0] as unknown as [{ near?: string }];
    expect(message.near).toBe("task-1");
  });

  it("leaves near out of the hello when not given", () => {
    const { plugin, post } = mounted();
    plugin.frame.dispatchEvent(new Event("load"));
    const [message] = post.mock.calls[0] as unknown as [object];
    expect("near" in message).toBe(false);
  });

  it("calls look on the frame when the look changes", async () => {
    const { bridge } = mounted();
    document.documentElement.dataset.theme = "dark";
    await flush();
    expect(bridge).toHaveBeenCalledTimes(1);
    const [method, look, timeout] = bridge.mock.calls[0] as unknown as [
      string,
      { dark: boolean },
      number,
    ];
    expect(method).toBe("look.changed");
    expect(look.dark).toBe(true);
    expect(timeout).toBe(2000);
  });

  it("ignores a failing look call", async () => {
    const { bridge } = mounted();
    bridge.mockRejectedValue(new Error("late"));
    const lost = vi.fn();
    process.on("unhandledRejection", lost);
    document.documentElement.dataset.theme = "dark";
    await flush();
    process.off("unhandledRejection", lost);
    expect(bridge).toHaveBeenCalledTimes(1);
    expect(lost).not.toHaveBeenCalled();
  });

  it("stops watching once the plugin is stopped", async () => {
    const { plugin, bridge } = mounted();
    plugin.stop();
    document.documentElement.dataset.theme = "dark";
    adopt("es-CL");
    await flush();
    expect(bridge).not.toHaveBeenCalled();
  });
});
