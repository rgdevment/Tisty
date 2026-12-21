import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { hello, onLook } from "./bridge";
import { recalled } from "./keeping";
import { wear } from "./look";
import { AGENTS, SPIN, TRAVEL } from "./ui/Brainsty";
import BrainstyView from "./ui/BrainstyView";

export async function start(into: HTMLElement) {
  const met = await hello();
  wear(met.look);
  let drawn = () => {};
  // Heard before anything is awaited: Tisty tells each look once, also while the view still starts.
  onLook((look) => {
    wear(look);
    drawn();
  });
  await recalled([TRAVEL, SPIN, AGENTS]);
  const root = createRoot(into);
  drawn = () =>
    root.render(
      <StrictMode>
        <BrainstyView near={met.near} />
      </StrictMode>,
    );
  drawn();
}
