import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import type { BlockSaid } from "tisty-api";
import { hello, onAsked, onCommands, saidOf } from "../sdk/bridge.ts";
import { holdBlock, proposeBlock, readBlock, writeBlock } from "./api/block.ts";
import { tellHeader } from "./api/header.ts";
import { copyImage, copyText, saveImage } from "./api/images.ts";
import { drawWithMermaid } from "./api/mermaid.ts";
import { DiagramWindow, type Hands } from "./ui/DiagramWindow.tsx";
import { drawer } from "./ui/drawing.ts";
import { NotRead } from "./ui/NotRead.tsx";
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
  why: saidOf,
  copyText,
  tellHeader,
  onButtons: (buttons) =>
    onCommands({
      save: async () => buttons.save(),
      export: ({ left }) => buttons.export(left ?? 0),
    }),
};

const root = createRoot(document.getElementById("root") ?? document.body);
let block: BlockSaid | null = null;
let refused: unknown = null;

function draw() {
  const { lang, dataset } = document.documentElement;
  const words = wordsIn(lang);
  if (block)
    root.render(
      <StrictMode>
        <DiagramWindow
          source={block.source}
          dark={dataset.theme === "dark"}
          asks={block.asks === true}
          language={lang}
          words={words}
          hands={hands}
        />
      </StrictMode>,
    );
  else if (refused)
    root.render(
      <NotRead why={saidOf(refused) ?? words.tryAgain} words={words} onRetry={() => void open()} />,
    );
}

async function open() {
  try {
    block = await readBlock();
  } catch (error) {
    refused = error;
  }
  draw();
}

onAsked("look.changed", draw);
await hello;
await open();
