import { hello, onAsked, saidOf } from "../sdk/bridge.ts";
import { keep, kept, recalled } from "./api/choices.ts";
import { cardOf, fileOf, networkNear } from "./api/network.ts";
import { pictureOf } from "./api/pictures.ts";
import { copyLink, leave, openFile, openThere, showInFolder } from "./api/places.ts";
import { readyWorker } from "./core/laying-out.ts";
import type { Hands } from "./ui/hands.ts";
import { LEGEND } from "./ui/legend.ts";
import { AGENTS, OPENED, SPIN, TRAVEL } from "./ui/network.ts";
import { painted } from "./ui/painted.ts";
import { brainstyView } from "./ui/view.ts";
import { t } from "./words/index.ts";

/** What Tisty says of a refusal, or the words of the view when it said none. */
export const why = (error: unknown): string => saidOf(error) ?? t("brainstyFailed");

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
  why,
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
  const view = brainstyView(into, { ...HANDS, ...hands });
  let isOpen = true;
  const read = async () => {
    // Tisty keeps the same words over this page until it is asked, so they are on screen first.
    await painted();
    if (!isOpen) return;
    const network = await networkNear(near);
    await choices;
    if (isOpen) view.show({ network });
  };
  read().catch((error: unknown) => {
    if (isOpen) view.show({ failed: why(error) });
  });
  return {
    redraw: view.redraw,
    close() {
      isOpen = false;
      view.close();
    },
  };
}

const withoutBrowserMenu = (event: Event) => {
  if (!(event.target as Element).closest("input, textarea")) event.preventDefault();
};

export async function start(into: Element) {
  let view: ReturnType<typeof open> | null = null;
  document.addEventListener("contextmenu", withoutBrowserMenu);
  // Heard before anything is awaited: Tisty tells each look once, also while the view still starts.
  onAsked("look.changed", () => view?.redraw());
  readyWorker();
  const { near } = await hello;
  view = open(into, { near, choices: recalled([TRAVEL, SPIN, AGENTS, LEGEND]) });
  return view;
}

const into = document.getElementById("root");
if (into) void start(into);
