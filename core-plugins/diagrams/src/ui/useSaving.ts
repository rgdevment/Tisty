import { useEffect, useState } from "react";
import type { BlockDecidedArgs } from "tisty-api";
import { asRead } from "./studio/read";

export interface Block {
  /** Told is a refusal Tisty has already explained to the person. */
  write(source: string): Promise<"written" | "changed" | "told">;
  /** Asks the person for the change, whose answer comes to `onDecided`. */
  propose(source: string): Promise<void>;
  read(): Promise<string>;
  /** Tells what is not written yet, or null, so nothing closes over it without asking. */
  hold(source: string | null): Promise<void>;
  onDecided(hear: (said: BlockDecidedArgs) => void): void;
}

/** The text of a diagram and what its document has of it. `asks` where Tisty shows each change to the person. */
export function useSaving(
  source: string,
  asks: boolean,
  block: Block,
  whyNot: (error: unknown) => string,
) {
  const [text, setText] = useState(source);
  const [kept, setKept] = useState(() => asRead(source));
  // Words in a field of the studio, which reach the text only once the field is left.
  const [typing, setTyping] = useState(false);
  const [saving, setSaving] = useState(false);
  // Tisty says in its header what went well, so only what did not is said here.
  const [notSaved, setNotSaved] = useState<string | null>(null);
  const [notHeld, setNotHeld] = useState(false);
  // What the document says now, when the block changed there since this window last knew it.
  const [theirs, setTheirs] = useState<string | null>(null);
  const [askedAgain, setAskedAgain] = useState(0);
  const unsaved = asRead(text) !== kept;
  const held = unsaved || typing ? text : null;

  const write = async () => {
    const said = await block.write(text);
    if (said === "changed") return setTheirs(await block.read());
    if (said === "told") return;
    setTheirs(null);
    setKept(asRead(text));
  };

  const saveAnyway = async () => {
    setSaving(true);
    setNotSaved(null);
    try {
      await (asks ? block.propose(text) : write());
      // A proposal goes on until the person decides.
      if (!asks) setSaving(false);
    } catch (error) {
      setSaving(false);
      setNotSaved(whyNot(error));
    }
  };

  const save = () => {
    if (saving || !unsaved) return;
    // Only their answer writes over what the document says now.
    if (theirs === null) void saveAnyway();
    else setAskedAgain((times) => times + 1);
  };

  useEffect(() => {
    block.onDecided(({ answer, source: says }) => {
      setSaving(false);
      if (answer === "done") {
        setTheirs(null);
        setKept(asRead(says));
      } else if (asRead(says) !== kept) setTheirs(says);
    });
  }, [block, kept]);

  useEffect(() => {
    let current = true;
    const refused = () => {
      if (!current) return;
      setNotHeld(held !== null);
      // Tisty asks before it closes over any words, so none are enough when it does not take these.
      if (held) block.hold("").catch(() => {});
    };
    block.hold(held).then(() => current && setNotHeld(false), refused);
    return () => {
      current = false;
    };
  }, [block, held]);

  const takeTheirs = () => {
    if (theirs === null) return;
    setText(theirs);
    setKept(asRead(theirs));
    setTheirs(null);
    setNotSaved(null);
  };

  return {
    text,
    setText,
    typing,
    setTyping,
    saving,
    notSaved,
    notHeld,
    theirs,
    // What Tisty calls not saved, so its button and its words never part.
    canSave: held !== null,
    askedAgain,
    save,
    saveAnyway,
    takeTheirs,
  };
}
