import { hello, onAsked, saidOf } from "../sdk/bridge.ts";
import { fitHeight, openWindow, readBlock, tellDrawing, tellPress } from "./api/block.ts";
import { copyImage, saveImage } from "./api/images.ts";
import { drawWithMermaid } from "./api/mermaid.ts";
import { barWith } from "./ui/bar.ts";
import { drawer } from "./ui/drawing.ts";
import { exportMenu } from "./ui/export-menu.ts";
import { figureWith } from "./ui/figure.ts";
import { roomFor } from "./ui/room.ts";
import { wordsIn } from "./words/index.ts";

const UNDER_MENU = 8;

const words = () => wordsIn(document.documentElement.lang);
const isDark = () => document.documentElement.dataset.theme === "dark";
const draw = drawer(drawWithMermaid);
let asked = 0;

function exportFrom(button: HTMLButtonElement) {
  const exported = {
    source,
    dark: isDark(),
    draw,
    images: { save: saveImage, copy: copyImage },
    why: saidOf,
  };
  const card = exportMenu(button, exported, words(), {
    done: bar.tell,
    failed: bar.tell,
    closed: () => room.atLeast(0),
  });
  // A menu cannot leave its frame, so the frame makes room for it while it is open.
  room.atLeast(card.offsetTop + card.offsetHeight + UNDER_MENU);
}

async function redraw({ writing = false } = {}) {
  asked += 1;
  const mine = asked;
  bar.setWords(words());
  await room.given();
  if (mine !== asked) return;
  const svg = await draw(source, isDark(), () => mine === asked);
  // Words half written that draw nothing leave the last drawing.
  if (mine !== asked || (writing && svg === null)) return;
  figure.show(svg, source);
  // The engine tells no change of size in a frame out of sight.
  room.measure();
  await tellDrawing(figure.shot(isDark()));
}

await hello;
const read = await readBlock();
let source = read.source;
const bar = barWith({ exportFrom, open: read.opens ? openWindow : null });
const figure = figureWith(bar.box, { press: tellPress });
document.body.append(figure.box);
const room = roomFor(figure.box, fitHeight);
onAsked("block.changed", (now) => {
  source = now.source;
  void redraw({ writing: true });
});
onAsked("look.changed", () => void redraw());
await redraw();
