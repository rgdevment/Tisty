import { onTold, tellWindows } from "../api/events";
import { pluginCaptures } from "../api/plugins";
import { type CaptureMode, modesOf } from "./captures";

// Past what the main window takes to open the plugins anew.
export const OPENS_WITHIN_MS = 10_000;

const openNow = () => pluginCaptures().then((open) => modesOf(open));
const among = (open: readonly CaptureMode[], mode: CaptureMode) =>
  open.some((one) => one.key === mode.key);

/** The modes open once the main window tried to have this one back, asked only when it is not open already. */
export const openedFor = async (mode: CaptureMode): Promise<readonly CaptureMode[]> => {
  const open = await openNow();
  if (among(open, mode)) return open;
  let tried = () => {};
  const answered = new Promise<void>((done) => {
    tried = done;
  });
  const timer = setTimeout(tried, OPENS_WITHIN_MS);
  const heard = await onTold("pluginTried", ({ payload }) => {
    if (payload === mode.plugin) tried();
  });
  try {
    await tellWindows("pluginWanted", mode.plugin);
    await answered;
  } finally {
    clearTimeout(timer);
    heard();
  }
  const now = await openNow();
  if (!among(now, mode)) throw { code: "captureShut", name: mode.name };
  return now;
};
