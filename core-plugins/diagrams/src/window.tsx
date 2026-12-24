import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { hello, onAsked } from "../sdk/bridge.ts";
import { holdBlock, proposeBlock, readBlock, writeBlock } from "./api/block.ts";
import { tellHeader } from "./api/header.ts";
import { copyImage, copyText, saveImage } from "./api/images.ts";
import { drawWithMermaid } from "./api/mermaid.ts";
import { DiagramWindow, type Hands } from "./ui/DiagramWindow.tsx";
import { drawer } from "./ui/drawing.ts";
import { wordsIn } from "./words/index.ts";

const hands: Hands = {
  block: {
    write: writeBlock,
    propose: proposeBlock,
    read: async () => (await readBlock()).source,
    hold: holdBlock,
    onDecided: (hear) => onAsked("block.decided", hear),
  },
  images: { save: saveImage, copy: copyImage },
  draw: drawer(drawWithMermaid),
  copyText,
  tellHeader,
  onCommand: (hear) => onAsked("command.run", hear),
};

await hello;
const { source, asks } = await readBlock();
const root = createRoot(document.getElementById("root") ?? document.body);

function draw() {
  const { lang, dataset } = document.documentElement;
  root.render(
    <StrictMode>
      <DiagramWindow
        source={source}
        dark={dataset.theme === "dark"}
        asks={asks === true}
        language={lang}
        words={wordsIn(lang)}
        hands={hands}
      />
    </StrictMode>,
  );
}

onAsked("look.changed", draw);
draw();
