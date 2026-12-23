import type { SheetChangedArgs } from "tisty-api";
import "./sheet.css";
import { addEntry, hear, hello, open, resize } from "./bridge";
import { composer, type Written } from "./composer";
import { wear } from "./look";
import { wordsIn } from "./words";

export async function start(into: HTMLElement): Promise<void> {
  const met = await hello();
  let shown: SheetChangedArgs | undefined = met.sheet;
  wear(met.look);

  const keep = async ({ text, note }: Written) => {
    const page = await addEntry({ type: "diary", text, ...(note && { note }) });
    if (page.id !== shown?.doc) void open({ kind: "doc", id: page.id });
  };
  const { box, say } = composer(wordsIn(met.look.language), keep);
  hear("look.changed", (look) => {
    wear(look);
    say(wordsIn(look.language));
  });
  hear("sheet.changed", (sheet) => {
    shown = sheet;
  });
  into.append(box);
  new ResizeObserver(() => {
    void resize({ height: Math.ceil(box.getBoundingClientRect().height) });
  }).observe(box);
}

void start(document.body);
