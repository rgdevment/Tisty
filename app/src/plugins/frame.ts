import type { CardChangedArgs, Hello, PageKind, SheetChangedArgs } from "tisty-api";
import { platform } from "tisty-platform";
import type { OpenPlugin } from "../api/pluginOpened";
import { API_VERSION } from "./api";
import { type Bridge, openBridge, type Wiring } from "./bridge";
import { kindsOf } from "./events";
import { failed, held, watched } from "./health";
import { theHall } from "./hearing";
import { holdsClicks } from "./heldClick";
import { isTistys, ownPlace } from "./homes";
import { openPlugins } from "./host";
import { hearsKeys } from "./keyed";
import { keysKept, walks } from "./keysKept";
import { follows, GESTURE, onChange, tellsLacking } from "./lacking";
import { LOOK_METHOD, LOOK_TIMEOUT_MS, lookNow, onLook } from "./look";
import { writes } from "./methods";
import { asksPermissions } from "./permissions";
import {
  onSettings,
  SETTINGS_METHOD,
  SETTINGS_PERMISSION,
  SETTINGS_TIMEOUT_MS,
} from "./settingsTold";
import { landed, unlanded, wasStopped } from "./unlanded";
import { fullOf, writing } from "./writing";

const originAt = (place?: string) => platform.abilities.schemeOrigin("tisty-plugin", place);
export const PLUGIN_ORIGIN = originAt();

const ID = /^[a-z](?:[a-z0-9]|-(?!-))*[a-z0-9]$/;
export const CHANGED_METHOD = "permissions.changed";
const CHANGED_TIMEOUT_MS = 2_000;
const SEGMENT = /^[A-Za-z0-9_-][A-Za-z0-9._-]*$/;

export interface PluginFrame {
  readonly frame: HTMLIFrameElement;
  readonly bridge: Bridge;
  // Whether its page finished loading.
  readonly loaded: boolean;
  stop(): void;
}

export function pluginAddress(id: string, entry = "index.html") {
  if (id.length < 3 || id.length > 40 || !ID.test(id)) throw new Error(`not a plugin id: ${id}`);
  if (!entry.split("/").every((one) => SEGMENT.test(one)))
    throw new Error(`not a path in a plugin: ${entry}`);
  return `${originAt(ownPlace(id))}/${id}/${entry}`;
}

let frames = 0;

export function mountPlugin(
  into: HTMLElement,
  plugin: {
    id: string;
    page: PageKind;
    entry?: string;
    hears?: readonly string[];
    near?: string;
    sheet?: SheetChangedArgs;
    card?: CardChangedArgs;
    /** Who it is, in a window that holds no list of the open ones. */
    from?: OpenPlugin;
  },
  wiring: Wiring,
  lookFrom: HTMLElement = document.documentElement,
): PluginFrame {
  const address = pluginAddress(plugin.id, plugin.entry);
  const frame = into.ownerDocument.createElement("iframe");
  frame.setAttribute("sandbox", "allow-scripts");
  frame.setAttribute("allow", "");
  frame.referrerPolicy = "no-referrer";
  frame.setAttribute("aria-label", plugin.id);
  // With another scheme than its page, the browser paints the frame opaque.
  const wears = (dark: boolean) => {
    frame.style.colorScheme = dark ? "dark" : "light";
  };
  wears(lookNow(lookFrom).dark);

  const channel = new MessageChannel();
  let unwatch = () => {};
  let letGo = () => {};
  let unpinged = () => {};
  let deaf = () => {};
  let unsettled = () => {};
  let unkeyed = () => {};
  let unfollowed = () => {};
  let unheld = () => {};
  let unkept = () => {};
  let failing = false;
  // Taken now: once Tisty stops it, it is in no list any more.
  const from = plugin.from ?? openPlugins().find((one) => one.id === plugin.id);
  const who = { id: plugin.id, name: from?.name ?? plugin.id };
  const bridge = openBridge(channel.port1, {
    ...wiring,
    methods: { ...wiring.methods, ...asksPermissions(plugin.id, wiring) },
    full: () => fullOf(plugin.id),
    onLined: (work, method, args) => {
      if (writes(method)) {
        writing(plugin.id, method, args, work);
        work.then(
          () => landed(plugin.id, method, args),
          (why) => {
            // Stopped by Tisty, its page is about to go too, though this window may not have heard yet.
            if (bridge.stopped || wiring.away?.() || wasStopped(why))
              unlanded(who, method, args, why, failing);
          },
        );
      }
      wiring.onLined?.(work, method, args);
    },
    onLacking: (method, args, lacks, acting) => {
      if (lacks.permission === GESTURE) return;
      const said = (args as { path?: unknown } | null)?.path;
      const path = typeof said === "string" ? said : undefined;
      follows(plugin.id, method, path, lacks);
      const option = wiring.methods[method]?.permission;
      if (option && acting) tellsLacking({ plugin: plugin.id, method, option, path, lacks });
    },
    onStopped: (fault) => {
      failing = fault !== undefined;
      unwatch();
      letGo();
      unpinged();
      deaf();
      unsettled();
      unkeyed();
      unfollowed();
      unheld();
      unkept();
      frame.remove();
      if (fault) void failed(plugin.id, fault);
      wiring.onStopped?.(fault);
    },
  });
  letGo = held(plugin.id, () => bridge.stop(), {
    address,
    shared: ownPlace(plugin.id) === undefined,
    nested: into.ownerDocument === document ? undefined : bridge,
  });
  unpinged = watched(plugin.id, bridge);
  unheld = holdsClicks(frame, bridge, platform.abilities);
  const hears = kindsOf(plugin.hears);
  if (hears.size) {
    frames += 1;
    deaf = theHall().join(`${plugin.id}#${frames}`, { plugin: plugin.id, bridge, hears });
  }
  if (wiring.grants.has(SETTINGS_PERMISSION)) {
    unsettled = onSettings(plugin.id, () => {
      if (!bridge.stopped)
        void bridge.call(SETTINGS_METHOD, {}, SETTINGS_TIMEOUT_MS).catch(() => {});
    });
  }
  unfollowed = onChange(plugin.id, () => {
    if (!bridge.stopped) void bridge.call(CHANGED_METHOD, {}, CHANGED_TIMEOUT_MS).catch(() => {});
  });
  // A plugin that does not answer a change of look keeps the one it had; it is told again at the next.
  unwatch = onLook((look) => {
    wears(look.dark);
    if (!bridge.stopped) void bridge.call(LOOK_METHOD, look, LOOK_TIMEOUT_MS).catch(() => {});
  }, lookFrom);

  let loads = 0;
  frame.addEventListener("load", () => {
    loads += 1;
    // A later load means the frame navigated: it never gets another port, and the first one carries only this plugin's grants.
    if (loads > 1) return bridge.stop("navigated");
    // A frame held to scripts alone has an opaque origin, so "*" is the only target that reaches it; the hello carries only the look and its port.
    const hello: Hello = {
      kind: "hello",
      api: API_VERSION,
      page: plugin.page,
      permissions: [...wiring.grants.keys()],
      look: lookNow(lookFrom),
      ...(plugin.near === undefined ? {} : { near: plugin.near }),
      ...(plugin.sheet === undefined ? {} : { sheet: plugin.sheet }),
      ...(plugin.card === undefined ? {} : { card: plugin.card }),
    };
    frame.contentWindow?.postMessage(hello, "*", [channel.port2]); // NOSONAR
  });

  const keys = keysKept(frame, isTistys(from), () => bridge.stop("flooded"));
  unkept = keys.stop;
  unkeyed = hearsKeys(frame, plugin.page, {
    ...wiring,
    onActed: (walking) => {
      if (walking) walks();
      wiring.onActed?.(walking);
    },
    onPressed: keys.pressed,
    onTurned: keys.turned,
  });
  frame.src = address;
  into.append(frame);
  return {
    frame,
    bridge,
    get loaded() {
      return loads > 0;
    },
    stop: () => bridge.stop(),
  };
}
