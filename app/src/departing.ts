import { noteTrouble, parted, partingStays, partingWaits } from "./core";
import { onDisk } from "./drafts";
import { fill, t } from "./locales";
import { openPlugins } from "./plugins/host";
import { followsLosses, stillWriting } from "./plugins/writing";
import { leftUnsaved, PATIENCE, unsettled } from "./saving";
import { sure } from "./sure";

const SHOWN_AFTER_MS = 1000;
const DRAFTS_WAIT_MS = 2000;

type Place = { element: HTMLElement; ranges: Range[] };

const placeIn = (doc: Document): Place | null => {
  // A page's frame is another realm, where `instanceof HTMLElement` is always false.
  const element = doc.activeElement as HTMLElement | null;
  if (!element || element === doc.body || typeof element.focus !== "function") return null;
  const selection = doc.getSelection();
  const ranges = Array.from({ length: selection?.rangeCount ?? 0 }, (_, at) =>
    (selection as Selection).getRangeAt(at).cloneRange(),
  );
  return { element, ranges };
};

const putBack = (doc: Document, place: Place) => {
  if (!place.element.isConnected) return;
  place.element.focus({ preventScroll: true });
  if (!place.ranges.length) return;
  const selection = doc.getSelection();
  selection?.removeAllRanges();
  for (const range of place.ranges) selection?.addRange(range);
};

// Staying gives the focus and the caret back where the person typed, or the next keys land nowhere.
const heldPlace = (): (() => void) => {
  const outer = placeIn(document);
  const frame = outer?.element.tagName === "IFRAME" ? (outer.element as HTMLIFrameElement) : null;
  const inner = frame?.contentDocument ? placeIn(frame.contentDocument) : null;
  const restore = () => {
    if (!outer) return;
    putBack(document, frame ? { ...outer, ranges: [] } : outer);
    if (frame?.contentDocument && inner) putBack(frame.contentDocument, inner);
  };
  return () => {
    restore();
    requestAnimationFrame(restore);
  };
};

// A draft the app is still writing reaches the disk before the window goes, unless the disk hangs.
const draftsWritten = async (): Promise<void> => {
  let late: ReturnType<typeof setTimeout> | undefined;
  const gaveUp = new Promise<void>((done) => {
    late = setTimeout(done, DRAFTS_WAIT_MS);
  });
  await Promise.race([onDisk(), gaveUp]).finally(() => clearTimeout(late));
};

const partedOnceWritten = async (): Promise<void> => {
  await draftsWritten();
  return parted();
};

const unsavedSaid = (plugins: readonly string[]): string => {
  const names = plugins.map((id) => openPlugins().find((one) => one.id === id)?.name ?? id);
  return names.length ? fill("partingUnsavedIn", names.join(", ")) : t("partingUnsaved");
};

// A plugin can write again as soon as it is answered, so it is waited for only as long as anything else.
const leftAnything = async (): Promise<boolean> => {
  const until = Date.now() + PATIENCE;
  let left = await leftUnsaved();
  while (!left && stillWriting() && Date.now() < until)
    left = await leftUnsaved(until - Date.now());
  return left;
};

const asked = async (): Promise<void> => {
  const losses = followsLosses();
  const asking = leftAnything();
  let shown: ReturnType<typeof setTimeout> | undefined;
  if (unsettled()) {
    void partingWaits(false).catch(() => {});
    shown = setTimeout(() => void partingWaits(true).catch(() => {}), SHOWN_AFTER_MS);
  }
  const unsaved = await asking.finally(() => clearTimeout(shown));
  const plugins = losses();
  if (!unsaved && !plugins.length) return partedOnceWritten();
  await partingWaits(true).catch(() => {});
  const back = heldPlace();
  if (await sure(unsavedSaid(plugins))) {
    await noteTrouble("saveStuck").catch(() => {});
    return partedOnceWritten();
  }
  back();
  return partingStays();
};

export const departing = (): Promise<void> => asked().catch(() => partingStays().catch(() => {}));
