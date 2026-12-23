import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { hello, onLook } from "./bridge";
import { recalled } from "./keeping";
import { wear } from "./look";
import { AGENTS, SPIN, TRAVEL } from "./ui/Brainsty";
import BrainstyView from "./ui/BrainstyView";
import { LEGEND } from "./ui/brainsty/Legend";
import { readyWorker } from "./ui/brainsty/layingOut";

const withoutBrowserMenu = (event: Event) => {
  if (!(event.target as Element).closest("input, textarea")) event.preventDefault();
};

export async function start(into: HTMLElement) {
  document.addEventListener("contextmenu", withoutBrowserMenu);
  readyWorker();
  const met = await hello();
  wear(met.look);
  const choices = recalled([TRAVEL, SPIN, AGENTS, LEGEND]);
  const root = createRoot(into);
  const drawn = () =>
    root.render(
      <StrictMode>
        <BrainstyView near={met.near} choices={choices} />
      </StrictMode>,
    );
  // Heard before anything else is awaited: Tisty tells each look once, also while the view still starts.
  onLook((look) => {
    wear(look);
    drawn();
  });
  drawn();
}
