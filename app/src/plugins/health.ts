import { onTold } from "../api/events";
import { pluginFailed, pluginsOpen, pluginWorked } from "../api/plugins";
import type { Bridge, Fault as Broke } from "./bridge";
import { openedWith } from "./carrying";
import { movesOut, parts, partsOnSilence } from "./homes";
import { openPlugins, setOpen } from "./host";
import { askWent, tellWent } from "./went";

// The watch asks each frame that talks to Tisty whether it is still there; any answer will do.
export const PING_METHOD = "ping";
// Well past a heavy layout on the frame's own thread, such as the brain viewer's first drawing.
export const PING_EVERY_MS = 20_000;
export const PING_WITHIN_MS = 10_000;
const SLEPT_PAST = 2;
// Asked only once a process has ended, so a page that is merely busy has this long to show it is alive.
export const FELL_WITHIN_MS = 2_000;

// Broken on the bridge, or with the process of its page ended.
type Fault = Broke | "fallen";

interface Page {
  readonly address: string;
  /** Whether it runs in the process Tisty's own share. */
  readonly shared: boolean;
  /** Whether it is inside the page of another frame, which the engine may not name when its process ends. */
  readonly nested?: boolean;
  readonly bridge?: Bridge;
}

interface Held {
  readonly id: string;
  readonly page: Page;
}

const frames = new Map<string, Map<() => void, Page | undefined>>();
// Told as ended, or being asked: each window hears what every other one is told, and a page ends once.
const doubted = new WeakSet<Page>();

// Each frame of a plugin, so a stop reaches all of them at once.
export function held(id: string, stop: () => void, page?: Page): () => void {
  const all = frames.get(id) ?? new Map();
  all.set(stop, page);
  frames.set(id, all);
  return () => {
    all.delete(stop);
    if (all.size === 0 && frames.get(id) === all) frames.delete(id);
  };
}

export function stopAll(id: string): void {
  for (const stop of [...(frames.get(id)?.keys() ?? [])]) stop();
  movesOut(id);
}

// A plugin that must not run any more: its frames stop and the window lets go of what it brought.
export function letGo(id: string): void {
  stopAll(id);
  setOpen(openPlugins().filter((one) => one.id !== id));
}

// What the person just changed holds at once, without a restart: the open list is asked for anew,
// and a plugin no longer in it stops wherever it still has a frame.
export async function reopened(): Promise<void> {
  const [open, went] = await Promise.all([openedWith(pluginsOpen), askWent()]);
  // One with no frame here may have hung in another window, so it moves out too.
  const were = new Set([...frames.keys(), ...openPlugins().map((one) => one.id)]);
  for (const id of were) if (!open.some((one) => one.id === id)) stopAll(id);
  tellWent(went);
  setOpen(open);
}

// A failure is told to Rust and never dropped; what Rust answers decides what the window does with the plugin.
export function failed(id: string, fault: Fault): Promise<void> {
  if (fault === "silent" && partsOnSilence(id)) return Promise.resolve();
  return pluginFailed(id, fault).then(
    async (said) => {
      if (said === "stopped") {
        letGo(id);
      } else if (said === "restored") {
        stopAll(id);
        await reopened();
      }
    },
    () => undefined,
  );
}

// With its process ended a page answers nothing more, and the engine paints a dead frame of its own in its place.
export async function fell(addresses: readonly string[]): Promise<void> {
  // What ends in another window is heard here too, so only the pages of this one count.
  const here = [...frames].map(([id, all]) =>
    [...all.values()].flatMap((page) => (page && !doubted.has(page) ? [{ id, page }] : [])),
  );
  const named = here.flat().filter(({ page }) => addresses.includes(page.address));
  for (const { page } of named) doubted.add(page);
  // A page may write any path as its own, though never another origin.
  const origins = new Set(addresses.map(originOf));
  const unsure = ({ page }: Held) =>
    origins.size ? origins.has(originOf(page.address)) : page.nested;
  // With nobody named it may be a page that only closed, and no busy one is to lose its work for that.
  const withinMs = origins.size ? FELL_WITHIN_MS : PING_WITHIN_MS;
  await Promise.all([
    ended(named),
    ...here.map(async (pages) => {
      const asked = pages.filter((one) => !named.includes(one) && unsure(one));
      const quiet = await Promise.all(asked.map(({ page }) => silent(page, withinMs)));
      await ended(asked.filter((_, at) => quiet[at]));
    }),
  ]);
}

const originOf = (address: string): string => address.split("/", 3).join("/");

async function ended(pages: readonly Held[]): Promise<void> {
  // What fell with the others says nothing of whose fault it was.
  if (pages.some(({ page }) => page.shared)) parts();
  const alone = new Set(pages.filter(({ page }) => !page.shared).map(({ id }) => id));
  await Promise.all([...alone].map((id) => failed(id, "fallen")));
}

async function silent(page: Page, withinMs: number): Promise<boolean> {
  const { bridge } = page;
  if (!bridge?.heard) return false;
  doubted.add(page);
  const asked = Date.now();
  try {
    await bridge.call(PING_METHOD, null, withinMs);
  } catch (error) {
    if (counted(bridge, error, asked, withinMs) === "silent") return true;
  }
  doubted.delete(page);
  return false;
}

export function hearsFalls(): () => void {
  const heard = onTold("pluginFell", ({ payload }) => void fell(payload));
  return () => void heard.then((off) => off()).catch(() => undefined);
}

export function worked(id: string): void {
  void pluginWorked(id).catch(() => undefined);
}

// What counts against a plugin from a call of Tisty's: only a frame that talks to Tisty is expected to answer,
// and a wait far past its limit means the computer slept with the timer, so no frame could have answered.
export function counted(
  bridge: Pick<Bridge, "stopped" | "heard">,
  error: unknown,
  asked: number,
  withinMs: number,
): Broke | undefined {
  const fault = faultOf(error);
  if (!fault || bridge.stopped || !bridge.heard) return undefined;
  if (fault === "silent" && Date.now() - asked > withinMs * SLEPT_PAST) return undefined;
  return fault;
}

// Only a reply the plugin sent, even one that says no, shows it is there; a refusal Tisty made before sending shows nothing.
export function answered(error: unknown): boolean {
  return (error as { code?: unknown } | null)?.code === "failed";
}

// What a call of Tisty's to a plugin found: silence and garbage count, any answer at all shows it is there.
export function faultOf(error: unknown): Broke | undefined {
  const code = (error as { code?: unknown } | null)?.code;
  if (code === "timeout") return "silent";
  if (code === "invalid") return "unreadable";
  return undefined;
}

// Only a frame that talks to Tisty is asked; silence or garbage counts, any answer, even a refusal, does not.
export function watched(
  id: string,
  bridge: Bridge,
  everyMs = PING_EVERY_MS,
  withinMs = PING_WITHIN_MS,
): () => void {
  const watch = setInterval(() => {
    if (bridge.stopped || !bridge.heard) return;
    const asked = Date.now();
    bridge.call(PING_METHOD, null, withinMs).catch((error: unknown) => {
      const fault = counted(bridge, error, asked, withinMs);
      if (fault) void failed(id, fault);
    });
  }, everyMs);
  return () => clearInterval(watch);
}
