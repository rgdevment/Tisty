import { useCallback, useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import type { CommandDone } from "tisty-api";
import type { Words } from "../words/index.ts";
import type { Draw } from "./drawing.ts";
import { exportMenu, type Images } from "./export-menu.ts";
import { button } from "./looks.ts";
import { letterOf, modKey } from "./studio/macKeys";
import { type DiagramKind, kindOf } from "./studio/read";
import { DiagramStudio } from "./studio/studio";
import { type Block, useSaving } from "./useSaving.ts";
import type { Why } from "./why.ts";

// One object for the life of the window, so the studio's hands stay the same between renders.
const LOOKS = { button };

/** What the window does out of itself. One object for its life. */
export interface Hands {
  readonly block: Block;
  readonly images: Images;
  readonly draw: Draw;
  readonly why: Why;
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
  /** How many times they pressed Save with this still unanswered. */
  readonly askedAgain: number;
  onTake(): void;
  onKeep(): void;
}

function Moved({ words, disabled, askedAgain, onTake, onKeep }: MovedProps) {
  const question = useRef<HTMLDivElement>(null);
  const [before] = useState(askedAgain);
  const again = askedAgain !== before;
  useEffect(() => {
    if (again && askedAgain) question.current?.focus();
  }, [again, askedAgain]);
  return (
    // biome-ignore lint/a11y/useSemanticElements: a fieldset draws a frame of its own.
    <div
      ref={question}
      role="group"
      aria-label={words.moved}
      tabIndex={-1}
      // The press may have been on Tisty's header, and then this page has no focus to show.
      className={`flex shrink-0 flex-wrap items-center gap-2 px-4 py-1.5 outline-none ${again ? "bg-accent-soft" : ""}`}
    >
      <p key={askedAgain} className="m-0 text-[12.5px] text-urgent" role="alert">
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
  // What they wrote may be lost, so that goes before the reason.
  const whyNotSaved = (error: unknown) => {
    const reasons = { invalid: words.tooLong, "too-big": words.tooLong };
    return `${words.notSaved} ${hands.why(error, reasons) ?? words.tryAgain}`;
  };
  const saving = useSaving(source, asks, hands.block, whyNotSaved);
  const { text, canSave, theirs } = saving;
  // What did not leave as an image or a copy is said only while the text is the one it was made from.
  const [notTaken, setNotTaken] = useState<{ text: string; said: string } | null>(null);
  const troubles = [
    saving.notSaved ?? (saving.notHeld && words.notHeld),
    notTaken?.text === text && notTaken.said,
  ];

  const kind = kindOf(text);
  useEffect(() => hands.tellHeader({ kind, canSave }), [hands, kind, canSave]);

  const exportFrom = (left: number): Promise<CommandDone> => {
    setNotTaken(null);
    const { draw, images, why } = hands;
    const exported = { source: text, dark, draw, images, why };
    return new Promise((done) =>
      exportMenu(left, exported, words, {
        // Tisty says it in its header.
        done: () => {},
        failed: (said) => setNotTaken({ text, said }),
        closed: (back) => done({ back }),
      }),
    );
  };

  const copyText = async (copied: string) => {
    setNotTaken(null);
    try {
      await hands.copyText(copied);
    } catch (error) {
      setNotTaken({ text, said: hands.why(error) ?? words.notExported });
      throw error;
    }
  };

  const latest = useRef({ saving, exportFrom, copyText });
  latest.current = { saving, exportFrom, copyText };
  const copy = useCallback((copied: string) => latest.current.copyText(copied), []);
  const save = useCallback(() => {
    // Words still in a field reach the text as it is left, and only then can be written.
    if (latest.current.saving.typing)
      flushSync(() => (document.activeElement as HTMLElement | null)?.blur());
    latest.current.saving.save();
  }, []);
  useEffect(() => {
    hands.onButtons({
      save,
      export: (left) => latest.current.exportFrom(left),
    });
  }, [hands, save]);
  useEffect(() => {
    const heard = (event: KeyboardEvent) => {
      if (!modKey(event) || letterOf(event) !== "s") return;
      event.preventDefault();
      save();
    };
    window.addEventListener("keydown", heard);
    return () => window.removeEventListener("keydown", heard);
  }, [save]);

  return (
    <main className="flex h-full flex-col bg-desk">
      {troubles.map(
        (trouble) =>
          trouble && (
            <p
              key={trouble}
              className="m-0 shrink-0 px-4 py-1.5 text-[12.5px] text-urgent"
              role="alert"
            >
              {trouble}
            </p>
          ),
      )}
      {theirs !== null && (
        <Moved
          words={words}
          disabled={saving.saving}
          askedAgain={saving.askedAgain}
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
        copy={copy}
        onTyping={saving.setTyping}
        looks={LOOKS}
      />
    </main>
  );
}
