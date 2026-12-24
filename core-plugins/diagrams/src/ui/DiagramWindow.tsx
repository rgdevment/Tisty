import { useEffect, useRef, useState } from "react";
import type { CommandDone } from "tisty-api";
import type { Words } from "../words/index.ts";
import type { Draw } from "./drawing.ts";
import { exportMenu, type Images } from "./export-menu.ts";
import { letterOf, modKey } from "./studio/macKeys";
import { type DiagramKind, kindOf } from "./studio/read";
import { DiagramStudio } from "./studio/studio";
import { type Block, useSaving } from "./useSaving.ts";

const button =
  "shrink-0 whitespace-nowrap rounded-md border border-line px-[11px] py-1 text-[12.5px] text-ink hover:bg-hover disabled:opacity-50";

// One object for the life of the window, so the studio's hands stay the same between renders.
const LOOKS = { button };

/** What the window does out of itself. One object for its life. */
export interface Hands {
  readonly block: Block;
  readonly images: Images;
  readonly draw: Draw;
  copyText(text: string): Promise<void>;
  /** Tells what the header shows, until what it gives back is called. */
  tellHeader(header: { kind: DiagramKind; canSave: boolean }): () => void;
  /** Hears the buttons of the header, whose menu opens at `left`. */
  onButtons(buttons: { save(): void; export(left: number): Promise<CommandDone> }): void;
}

interface Props {
  readonly source: string;
  readonly dark: boolean;
  /** Where Tisty shows each change to the person and writes it itself, as in an assistant's file. */
  readonly asks: boolean;
  readonly language: string;
  readonly words: Words;
  readonly hands: Hands;
}

interface MovedProps {
  readonly words: Words;
  readonly disabled: boolean;
  onTake(): void;
  onKeep(): void;
}

function Moved({ words, disabled, onTake, onKeep }: MovedProps) {
  return (
    <div className="flex shrink-0 flex-wrap items-center gap-2 px-4 py-1.5">
      <p className="m-0 text-[12.5px] text-urgent" role="alert">
        {words.moved}
      </p>
      <button type="button" className={button} disabled={disabled} onClick={onTake}>
        {words.takeTheirs}
      </button>
      <button type="button" className={button} disabled={disabled} onClick={onKeep}>
        {words.keepMine}
      </button>
    </div>
  );
}

/** The window a diagram is worked on in, by hand or in its text. */
export function DiagramWindow({ source, dark, asks, language, words, hands }: Props) {
  const saving = useSaving(source, asks, hands.block);
  const { text, still, theirs } = saving;
  // What an export said holds only while the text is the one it was made from.
  const [notExported, setNotExported] = useState<{ text: string; said: string } | null>(null);
  const troubles = [
    saving.notSaved && words.notSaved,
    saving.notHeld && words.notHeld,
    notExported?.text === text && notExported.said,
  ];
  const trouble = troubles.find((one) => one);

  const kind = kindOf(text);
  useEffect(() => hands.tellHeader({ kind, canSave: !still }), [hands, kind, still]);

  const exportFrom = (left: number): Promise<CommandDone> => {
    setNotExported(null);
    const exported = { source: text, dark, draw: hands.draw, images: hands.images };
    return new Promise((done) =>
      exportMenu(left, exported, words, {
        // Tisty says it in its header.
        done: () => {},
        failed: (said) => setNotExported({ text, said }),
        closed: (back) => done({ back }),
      }),
    );
  };

  const latest = useRef({ save: saving.save, exportFrom });
  latest.current = { save: saving.save, exportFrom };
  useEffect(() => {
    hands.onButtons({
      save: () => latest.current.save(),
      export: (left) => latest.current.exportFrom(left),
    });
  }, [hands]);
  useEffect(() => {
    const heard = (event: KeyboardEvent) => {
      if (!modKey(event) || letterOf(event) !== "s") return;
      event.preventDefault();
      latest.current.save();
    };
    window.addEventListener("keydown", heard);
    return () => window.removeEventListener("keydown", heard);
  }, []);

  return (
    <main className="flex h-full flex-col bg-desk">
      {trouble && (
        <p className="m-0 shrink-0 px-4 py-1.5 text-[12.5px] text-urgent" role="alert">
          {trouble}
        </p>
      )}
      {theirs !== null && (
        <Moved
          words={words}
          disabled={saving.saving}
          onTake={saving.takeTheirs}
          onKeep={() => void saving.saveAnyway()}
        />
      )}
      <DiagramStudio
        text={text}
        onText={saving.setText}
        dark={dark}
        locale={language}
        draw={hands.draw}
        copy={hands.copyText}
        onTyping={saving.setTyping}
        looks={LOOKS}
      />
    </main>
  );
}
