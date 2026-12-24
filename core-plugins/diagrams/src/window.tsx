import "./window.css";
import { StrictMode, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import type { CommandDone } from "tisty-api";
import { call, hello, onCommand, onDecided, onLook, Refused } from "./bridge";
import { drawing } from "./drawing";
import { exportChoices } from "./exports";
import { wear } from "./look";
import { menu } from "./menu";
import { locale, t } from "./own";
import { letterOf, modKey } from "./studio/macKeys";
import { asRead, kindOf } from "./studio/read";
import { DiagramStudio } from "./studio/studio";

const button =
  "shrink-0 whitespace-nowrap rounded-md border border-line px-[11px] py-1 text-[12.5px] text-ink hover:bg-hover disabled:opacity-50";

// One object for the life of the window, so the studio's hands stay the same between renders.
const LOOKS = { button };

const KINDS = ["mindmap", "erDiagram", "flowchart", "classDiagram", "other"] as const;

// Tisty takes so many of these in a while, and refuses the rest.
const AGAIN_MS = 1_000;

const copied = (text: string) => call("ui.copy", { text }).then(() => undefined);

// `asks` where Tisty shows each change to the person and writes it itself, as in an assistant's file.
export function DiagramWindow({
  source,
  dark,
  asks = false,
}: Readonly<{ source: string; dark: boolean; asks?: boolean }>) {
  const [text, setText] = useState(source);
  const [kept, setKept] = useState(() => asRead(source));
  const [saving, setSaving] = useState(false);
  // Tisty says in its header what went well, so only what did not is said here.
  const [notSaved, setNotSaved] = useState(false);
  // What an export said holds only while the text is the one it was made from.
  const [notExported, setNotExported] = useState<string | null>(null);
  // What the document says now, when the block changed there since this window last knew it.
  const [theirs, setTheirs] = useState<string | null>(null);
  const unsaved = asRead(text) !== kept;
  const held = unsaved ? text : null;

  const written = async () => {
    setSaving(true);
    setNotSaved(false);
    try {
      await call("block.update", { source: text });
      setTheirs(null);
      setKept(asRead(text));
    } catch (error) {
      if (!(error instanceof Refused && error.code === "changed")) return setNotSaved(true);
      await call("block.get", {}).then(
        ({ source: now }) => setTheirs(now),
        () => setNotSaved(true),
      );
    } finally {
      setSaving(false);
    }
  };

  const proposed = async () => {
    setSaving(true);
    setNotSaved(false);
    try {
      await call("block.propose", { source: text });
    } catch {
      setSaving(false);
      setNotSaved(true);
    }
  };

  const save = () => {
    if (unsaved && !saving && theirs === null) void (asks ? proposed() : written());
  };

  useEffect(() => {
    onDecided(({ answer, source: says }) => {
      setSaving(false);
      if (answer === "done") {
        setTheirs(null);
        setKept(asRead(says));
      } else if (asRead(says) !== kept) setTheirs(says);
    });
  }, [kept]);

  const takeTheirs = () => {
    if (theirs === null) return;
    setText(theirs);
    setKept(asRead(theirs));
    setTheirs(null);
    setNotSaved(false);
  };

  // Tisty asks before the window closes over what is not written yet.
  useEffect(() => {
    call("block.hold", { source: held }).catch(() => {});
  }, [held]);

  const latest = useRef(save);
  latest.current = save;
  const kind = kindOf(text);
  const still = !unsaved || saving || theirs !== null;
  useEffect(() => {
    const items = [
      ...KINDS.map((one) => ({
        kind: "bar" as const,
        id: `kind-${one.toLowerCase()}`,
        active: one === kind,
      })),
      { kind: "bar" as const, id: "save", disabled: still },
    ];
    let current = true;
    let again = 0;
    const told = () =>
      void call("ui.setItems", { items }).catch((error) => {
        if (current && error instanceof Refused && error.code === "busy")
          again = window.setTimeout(told, AGAIN_MS);
      });
    told();
    return () => {
      current = false;
      clearTimeout(again);
    };
  }, [kind, still]);
  const exporting = useRef((_left: number): Promise<CommandDone | null> => Promise.resolve(null));
  exporting.current = (left) => {
    setNotExported(null);
    return new Promise((done) =>
      menu(
        left,
        t("export"),
        exportChoices(
          text,
          dark,
          () => {},
          () => setNotExported(text),
        ),
        (back) => done({ back }),
      ),
    );
  };
  useEffect(() => {
    onCommand(async ({ command, left }) => {
      if (command === "export") return exporting.current(left ?? 0);
      latest.current();
      return null;
    });
  }, []);
  useEffect(() => {
    const heard = (event: KeyboardEvent) => {
      if (!modKey(event) || letterOf(event) !== "s") return;
      event.preventDefault();
      latest.current();
    };
    window.addEventListener("keydown", heard);
    return () => window.removeEventListener("keydown", heard);
  }, []);

  return (
    <main className="flex h-full flex-col bg-desk">
      {(notSaved || notExported === text) && (
        <p className="m-0 shrink-0 px-4 py-1.5 text-[12.5px] text-urgent" role="alert">
          {t(notSaved ? "notSaved" : "notExported")}
        </p>
      )}
      {theirs !== null && (
        <div className="flex shrink-0 flex-wrap items-center gap-2 px-4 py-1.5">
          <p className="m-0 text-[12.5px] text-urgent" role="alert">
            {t("moved")}
          </p>
          <button type="button" className={button} disabled={saving} onClick={takeTheirs}>
            {t("takeTheirs")}
          </button>
          <button
            type="button"
            className={button}
            disabled={saving}
            onClick={() => void (asks ? proposed() : written())}
          >
            {t("keepMine")}
          </button>
        </div>
      )}
      <DiagramStudio
        text={text}
        onText={setText}
        dark={dark}
        locale={locale()}
        draw={drawing}
        copy={copied}
        looks={LOOKS}
      />
    </main>
  );
}

export async function start(into: HTMLElement) {
  const met = await hello();
  wear(met.look);
  let { dark } = met.look;
  let drawn = () => {};
  // Heard before anything is awaited: Tisty tells each look once, also while the window still starts.
  onLook((look) => {
    wear(look);
    dark = look.dark;
    drawn();
  });
  const { source, asks } = await call("block.get", {});
  const root = createRoot(into);
  drawn = () =>
    root.render(
      <StrictMode>
        <DiagramWindow source={source} dark={dark} asks={asks === true} />
      </StrictMode>,
    );
  drawn();
}

const into = document.getElementById("root");
if (into) void start(into);
