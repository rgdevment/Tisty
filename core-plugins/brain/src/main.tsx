import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { hello, onLook } from "./bridge";
import { recalled } from "./keeping";
import { wear } from "./look";
import { AGENTS, SPIN, TRAVEL } from "./ui/Brainsty";
import BrainstyView from "./ui/BrainstyView";
import { LEGEND } from "./ui/brainsty/Legend";

const withoutBrowserMenu = (event: Event) => {
  if (!(event.target as Element).closest("input, textarea")) event.preventDefault();
};

export async function start(into: HTMLElement) {
  document.addEventListener("contextmenu", withoutBrowserMenu);
  const met = await hello();
  wear(met.look);
  let drawn = () => {};
  // Heard before anything is awaited: Tisty tells each look once, also while the view still starts.
  onLook((look) => {
    wear(look);
    drawn();
  });
  await recalled([TRAVEL, SPIN, AGENTS, LEGEND]);
  const root = createRoot(into);
  drawn = () =>
    root.render(
      <StrictMode>
        <BrainstyView near={met.near} />
      </StrictMode>,
    );
  drawn();
}
