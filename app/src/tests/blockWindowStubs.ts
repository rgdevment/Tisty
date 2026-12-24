import { vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

export const pluginBlock = vi.fn();
export const answers = vi.fn();
export const pluginBlockOrder = vi.fn();
export const pluginSave = vi.fn();
export const pluginCopy = vi.fn();
export const pluginItems = vi.fn();
export const pluginItemsForget = vi.fn();
export const pluginWorked = vi.fn();
export const pluginFailed = vi.fn();

export const apiPlugins = {
  pluginBlock: (asked: { kind: string }) =>
    asked.kind === "answers" ? Promise.resolve(answers()) : pluginBlock(asked),
  pluginBlockOrder: () => pluginBlockOrder(),
  pluginSave: (...asked: unknown[]) => pluginSave(...asked),
  pluginCopy: (...asked: unknown[]) => pluginCopy(...asked),
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginItems: () => pluginItems(),
  pluginItemsForget: (id: string) => pluginItemsForget(id),
  pluginWorked: (id: string) => pluginWorked(id),
  pluginFailed: (...asked: unknown[]) => pluginFailed(...asked),
};

type Told = { word: string; then: (said: { payload: unknown }) => void };
export const listening = new Set<Told>();

export const tells = (word: string, payload?: unknown) => {
  for (const one of listening) if (one.word === word) one.then({ payload });
};

export const apiEvents = (original: object) => ({
  ...original,
  onToldHere: (word: string, then: Told["then"]) => {
    const one = { word, then };
    listening.add(one);
    return Promise.resolve(() => {
      listening.delete(one);
    });
  },
});

export const tauriWindow = {
  getCurrentWindow: () => ({
    isMaximized: () => Promise.resolve(false),
    onResized: () => Promise.resolve(() => {}),
    close: vi.fn(),
    minimize: vi.fn(),
    toggleMaximize: vi.fn(),
    startDragging: vi.fn(),
  }),
};

type Wiring = {
  methods: Record<
    string,
    {
      permission: string;
      lasting?: true;
      patient?: true;
      run(a: unknown, ...more: unknown[]): Promise<unknown>;
    }
  >;
  grants: Map<string, unknown>;
  onActed?: () => void;
  onStopped?: () => void;
  acting: () => boolean;
};
export const framing = { overAPort: false };
export const mounts: {
  bridge: { stopped: boolean; heard: boolean };
  page?: MessagePort;
  plugin: { id: string; entry?: string };
  wiring: Wiring;
  call: ReturnType<typeof vi.fn>;
  stop: ReturnType<typeof vi.fn>;
}[] = [];

export const pluginFrame = async (real: object) => {
  const { openBridge } =
    await vi.importActual<typeof import("../plugins/bridge")>("../plugins/bridge");
  return {
    ...real,
    mountPlugin: vi.fn(
      (into: HTMLElement, plugin: { id: string; entry?: string }, wiring: Wiring) => {
        const frame = into.ownerDocument.createElement("iframe");
        into.append(frame);
        const call = vi.fn().mockResolvedValue(null);
        const stop = vi.fn();
        if (!framing.overAPort) {
          const bridge = { call, stop, stopped: false, heard: false };
          mounts.push({ plugin, wiring, call, stop, bridge });
          return { frame, bridge, stop };
        }
        const channel = new MessageChannel();
        const bridge = openBridge(channel.port1, wiring as never);
        mounts.push({ plugin, wiring, call, stop, bridge, page: channel.port2 });
        return { frame, bridge, stop: () => bridge.stop() };
      },
    ),
  };
};

export const plugin = (granted: string[], window?: string): OpenPlugin => ({
  id: "charts",
  name: "Charts",
  granted,
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [
      { language: "chart", title: "Chart", entry: "block.html", ...(window ? { window } : {}) },
    ],
  },
});

export const reset = () => {
  mounts.length = 0;
  listening.clear();
  framing.overAPort = false;
  pluginBlock.mockReset().mockResolvedValue(null);
  answers.mockReset();
  pluginBlockOrder.mockReset().mockResolvedValue(0);
  pluginSave.mockReset().mockResolvedValue({ answer: "done" });
  pluginCopy.mockReset().mockResolvedValue(null);
  pluginItems.mockReset().mockResolvedValue([]);
  pluginItemsForget.mockReset().mockResolvedValue(undefined);
  pluginWorked.mockReset().mockResolvedValue(undefined);
  pluginFailed.mockReset().mockResolvedValue("counted");
};
