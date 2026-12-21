import "./view.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { hello, onLook } from "./bridge";
import { recalled } from "./keeping";
import { wear } from "./look";
import { AGENTS, SPIN, TRAVEL } from "./ui/Brainsty";
import BrainstyView from "./ui/BrainstyView";

async function start(into: HTMLElement) {
  const met = await hello();
  wear(met.look);
  await recalled([TRAVEL, SPIN, AGENTS]);
  const root = createRoot(into);
  const drawn = () =>
    root.render(
      <StrictMode>
        <BrainstyView near={met.near} />
      </StrictMode>,
    );
  onLook((look) => {
    wear(look);
    drawn();
  });
  drawn();
}

const into = document.getElementById("root");
if (into) void start(into);
