import { hello, onAsked, saidOf } from "../sdk/bridge.ts";
import { keep, kept, recalled } from "./api/choices.ts";
import { cardOf, fileOf, groupsNow, networkNear } from "./api/network.ts";
import { pictureOf } from "./api/pictures.ts";
import { copyLink, leave, openFile, openThere, showInFolder } from "./api/places.ts";
import { readyWorker } from "./core/laying-out.ts";
import type { Hands } from "./ui/hands.ts";
import { OPENED } from "./ui/network.ts";
import { painted } from "./ui/painted.ts";
import { brainstyView } from "./ui/view.ts";
import { t, type Word } from "./words/index.ts";

/** What Tisty says of a refusal, or these words of the view when it said none. */
export const why = (error: unknown, instead: Word): string => saidOf(error) ?? t(instead);

const HANDS: Hands = {
  open: openThere,
  leave,
  cardOf,
  fileOf,
  pictureOf,
  openFile,
  showInFolder,
  copyLink,
  kept,
  keep,
  why: (error) => why(error, "brainstyNotDone"),
};

interface How {
  /** What was open in Tisty, which the network is read around. */
  readonly near?: string;
  /** What the person left chosen, read beside the network: the drawing waits for both, as it starts from them. */
  readonly choices?: Promise<void>;
  readonly hands?: Partial<Hands>;
}

/** Opens the view and reads the network into it. */
export function open(into: Element, { near, choices, hands }: How = {}) {
  performance.mark(OPENED);
  let isOpen = true;
  const asked = async () => {
    // Tisty keeps the same words over this page until it is asked, so they are on screen first.
    await painted();
    if (!isOpen) return;
    const network = await networkNear(near);
    await choices;
    if (isOpen) view.show({ network });
  };
  const read = () => {
    asked().catch((error: unknown) => {
      if (isOpen) view.show({ failed: why(error, "brainstyFailed") });
    });
  };
  const view = brainstyView(into, { ...HANDS, ...hands }, () => {
    view.wait();
    read();
  });
  read();
  return {
    redraw: view.redraw,
    regroup: view.regroup,
    close() {
      isOpen = false;
      view.close();
    },
  };
}

const withoutBrowserMenu = (event: Event) => {
  if (!(event.target as Element).closest("input, textarea")) event.preventDefault();
};

// Several changes come together, as when a whole folder is brought in, and one reading tells them all.
const SETTLED_MS = 400;

export async function start(into: Element) {
  let view: ReturnType<typeof open> | null = null;
  let settling: ReturnType<typeof setTimeout> | undefined;
  document.addEventListener("contextmenu", withoutBrowserMenu);
  // Heard before anything is awaited: Tisty tells each look once, also while the view still starts.
  onAsked("look.changed", () => view?.redraw());
  onAsked("events.changed", () => {
    clearTimeout(settling);
    settling = setTimeout(() => {
      groupsNow().then(
        (now) => view?.regroup(now),
        (error: unknown) => console.warn("the folders could not be read again", error),
      );
    }, SETTLED_MS);
  });
  readyWorker();
  const { near } = await hello;
  view = open(into, { near, choices: recalled() });
  return view;
}

const into = document.getElementById("root");
if (into) void start(into);
