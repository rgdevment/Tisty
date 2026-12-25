import { hello, onAsked } from "../sdk/bridge.ts";
import { drawWithMermaid } from "./api/mermaid.ts";
import { drawer } from "./ui/drawing.ts";
import { measured } from "./ui/measured.ts";

const draw = drawer(drawWithMermaid);

onAsked("block.draw", async ({ source, dark }) => {
  await hello;
  const svg = await draw(source, dark);
  // Told it could not, Tisty lets the block leave as its code.
  if (!svg) throw new Error("unreadable");
  return measured(svg);
});
