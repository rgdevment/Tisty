import { createRoot } from "react-dom/client";
import type { Look, SheetChangedArgs } from "tisty-api";
import "./sheet.css";
import { hear, hello } from "./bridge";
import Ideas from "./Ideas";
import { wear } from "./look";
import { wordsIn } from "./words";

export async function start(into: HTMLElement): Promise<void> {
  const met = await hello();
  let look: Look = met.look;
  let sheet: SheetChangedArgs | undefined = met.sheet;
  const readsTasks = met.permissions.includes("tasks.read");
  let turn = 0;
  const root = createRoot(into);
  const draw = () => {
    if (!sheet?.doc) return;
    root.render(
      <Ideas
        sheet={sheet}
        turn={turn}
        words={wordsIn(look.language)}
        language={look.language}
        readsTasks={readsTasks}
      />,
    );
  };
  hear("look.changed", (next) => {
    look = next;
    wear(look);
    draw();
  });
  hear("sheet.changed", (next) => {
    sheet = next;
    turn += 1;
    draw();
  });
  wear(look);
  draw();
}

const into = document.getElementById("root");
if (into) void start(into);
