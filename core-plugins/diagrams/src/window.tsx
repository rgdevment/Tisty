import "./window.css";
import { StrictMode, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { call, hello, onDecided, onLook, Refused } from "./bridge";
import { drawing } from "./drawing";
import { exportChoices } from "./exports";
import { wear } from "./look";
import { menu } from "./menu";
import { locale, t } from "./own";
import { letterOf, modKey } from "./studio/macKeys";
import { asRead, kindName, kindOf } from "./studio/read";
import { DiagramStudio } from "./studio/studio";

const button =
  "shrink-0 whitespace-nowrap rounded-md border border-line px-[11px] py-1 text-[12.5px] text-ink hover:bg-hover disabled:opacity-50";
const tinted =
  "shrink-0 whitespace-nowrap rounded-md bg-accent-soft px-[11px] py-1 text-[12.5px] font-semibold text-accent hover:brightness-95 disabled:opacity-50";

// One object for the life of the window, so the studio's hands stay the same between renders.
const LOOKS = { button };

const copied = (text: string) => call("ui.copy", { kind: "text", text }).then(() => undefined);

const stateOf = (saving: boolean, unsaved: boolean) => {
  if (saving) return t("saving");
  return t(unsaved ? "unsaved" : "saved");
};

// `asks` where Tisty shows each change to the person and writes it itself, as in an assistant's file.
export function DiagramWindow({
  source,
  dark,
  asks = false,
}: Readonly<{ source: string; dark: boolean; asks?: boolean }>) {
  const [text, setText] = useState(source);
  const [kept, setKept] = useState(() => asRead(source));
  const [saving, setSaving] = useState(false);
  // What an export said holds only while the text is the one it was made from.
  const [told, setTold] = useState<{ said: string; of: string } | null>(null);
  const [amiss, setAmiss] = useState(false);
  // What the document says now, when the block changed there since this window last knew it.
  const [theirs, setTheirs] = useState<string | null>(null);
  const unsaved = asRead(text) !== kept;
  const held = unsaved ? text : null;

  const written = async () => {
    setSaving(true);
    setAmiss(false);
    try {
      await call("block.update", { source: text });
      setTheirs(null);
      setKept(asRead(text));
    } catch (error) {
      if (!(error instanceof Refused && error.code === "changed")) return setAmiss(true);
      await call("block.get", {}).then(
        ({ source: now }) => setTheirs(now),
        () => setAmiss(true),
      );
    } finally {
      setSaving(false);
    }
  };

  const proposed = async () => {
    setSaving(true);
    setAmiss(false);
    try {
      await call("block.propose", { source: text });
    } catch {
      setSaving(false);
      setAmiss(true);
    }
  };

  const save = () => {
    if (unsaved && !saving && theirs === null) void (asks ? proposed() : written());
  };

  useEffect(() => {
    onDecided(({ accepted, source: says }) => {
      setSaving(false);
      if (accepted) {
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
  };

  // Tisty asks before the window closes over what is not written yet.
  useEffect(() => {
    call("block.hold", { source: held }).catch(() => {});
  }, [held]);

  const latest = useRef(save);
  latest.current = save;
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
      <header className="flex h-11 shrink-0 items-center gap-2 border-b border-hair bg-panel px-3.5">
        <span className="min-w-0 flex-1 truncate text-[12.5px] text-soft">
          {kindName(kindOf(text), locale())}
        </span>
        {told?.of === text && <span className="text-[12px] text-accent">{told.said}</span>}
        {amiss && (
          <span role="alert" className="text-[12px] text-urgent">
            {t("notSaved")}
          </span>
        )}
        <output className="text-[12px] text-faint">{stateOf(saving, unsaved)}</output>
        <button
          type="button"
          className={button}
          aria-haspopup="menu"
          onClick={(event) =>
            menu(
              event.currentTarget,
              t("export"),
              exportChoices(text, dark, (said) => setTold({ said, of: text })),
            )
          }
        >
          {`${t("export")} ▾`}
        </button>
        <button
          type="button"
          className={tinted}
          disabled={!unsaved || saving || theirs !== null}
          onClick={save}
        >
          {t("save")}
        </button>
      </header>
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
