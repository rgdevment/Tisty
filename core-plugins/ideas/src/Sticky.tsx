import { type CSSProperties, type ReactNode, useEffect, useRef, useState } from "react";
import { IDEA_AT_MOST, type Note } from "./board";
import { CHECK, FILE } from "./icons";
import { hueOf, shapeOf, whenOf } from "./note";
import Pin from "./Pin";
import type { Words } from "./words";

const LEFT_FROM = 40;
const EARLIER = new Set(["ArrowUp", "ArrowLeft"]);
const LATER = new Set(["ArrowDown", "ArrowRight"]);

const onMac = /mac/i.test(navigator.userAgent);
const moves = (event: React.KeyboardEvent): boolean =>
  onMac ? event.ctrlKey && event.altKey && !event.metaKey && !event.shiftKey : event.altKey;

const MOVE_SHORTCUTS = onMac
  ? "Control+Alt+ArrowUp Control+Alt+ArrowDown"
  : "Alt+ArrowUp Alt+ArrowDown";

function Glyph({ paths }: { readonly paths: readonly string[] }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" className="glyph">
      {paths.map((path) => (
        <path key={path} d={path} />
      ))}
    </svg>
  );
}

interface Props {
  readonly note: Note;
  readonly nth: number;
  readonly shown: number;
  readonly words: Words;
  readonly language: string;
  readonly reading: boolean;
  readonly focused: boolean;
  readonly lift: { readonly dx: number; readonly dy: number } | null;
  readonly target: boolean;
  readonly by?: string;
  readonly strip?: ReactNode;
  readonly onLift: (x: number, y: number) => void;
  readonly onMove: (by: number) => void;
  readonly onText: (text: string) => void;
  readonly onLeft: (text: string) => void;
  readonly onDrop: () => void;
  readonly onFile: () => void;
  readonly onTask: () => void;
}

export default function Sticky(props: Props) {
  const { note, nth, words, reading, focused, lift, strip } = props;
  const shape = shapeOf(note.heading, nth);
  const kept = hueOf(note.heading);
  const box = useRef<HTMLTextAreaElement>(null);
  const [used, setUsed] = useState(note.text.length);
  const [reached, setReached] = useState(false);
  const told = useRef(note.text);

  useEffect(() => {
    if (focused) box.current?.focus();
  }, [focused]);
  useEffect(() => {
    if (note.text === told.current || !box.current) return;
    told.current = note.text;
    box.current.value = note.text;
    setUsed(note.text.length);
  }, [note.text]);

  const typed = (value: string) => {
    setUsed(value.length);
    const said = value.trim();
    if (!said || said === told.current) return;
    told.current = said;
    props.onText(said);
  };
  const nudge = shape.nudge * 6;
  const left = IDEA_AT_MOST - used;
  const style = {
    rotate: lift ? "0deg" : `${shape.tilt}deg`,
    translate: lift ? `${nudge + lift.dx}px ${lift.dy}px` : `${nudge}px 0`,
    marginTop: `${shape.drop * 10}px`,
    marginInline: `${shape.space * 5}px`,
    "--angle": `${shape.angle}deg`,
    "--along": `${shape.along}%`,
  } as CSSProperties;

  return (
    <li
      className="sticky"
      data-shown={props.shown}
      data-key={`${note.heading}#${nth}`}
      data-hue={kept >= 0 ? kept : shape.hue}
      data-wide={shape.wide}
      data-hold={shape.hold}
      data-pin={shape.pin}
      data-lifted={lift ? "" : undefined}
      data-target={props.target ? "" : undefined}
      data-marked={strip ? "" : undefined}
      style={style}
      onPointerEnter={() => setReached(true)}
      onFocus={() => setReached(true)}
      onPointerDown={(event) => {
        if (reading || event.button !== 0) return;
        if ((event.target as HTMLElement).closest("textarea, button")) return;
        event.preventDefault();
        props.onLift(event.clientX, event.clientY);
      }}
      onKeyDown={(event) => {
        if (reading || !moves(event)) return;
        const by = EARLIER.has(event.key) ? -1 : LATER.has(event.key) ? 1 : 0;
        if (!by) return;
        event.preventDefault();
        props.onMove(by);
      }}
    >
      {shape.hold === "pin" ? <Pin /> : <span aria-hidden="true" className="hold" />}
      {strip && (
        <span className="corner" title={props.by}>
          ◆
        </span>
      )}
      <p className="when">{whenOf(note.heading, props.language)}</p>
      {reading ? (
        <p className="words">{note.text}</p>
      ) : (
        <textarea
          ref={box}
          className="words"
          aria-label={words.words}
          aria-keyshortcuts={MOVE_SHORTCUTS}
          defaultValue={note.text}
          maxLength={IDEA_AT_MOST}
          rows={Math.max(3, note.text.split("\n").length + 1)}
          onChange={(event) => typed(event.currentTarget.value)}
          onBlur={(event) => props.onLeft(event.currentTarget.value.trim())}
        />
      )}
      {strip}
      {!reading && !strip && left <= LEFT_FROM && (
        <span className="left" data-none={left <= 0 ? "" : undefined} aria-live="polite">
          {left}
        </span>
      )}
      {!reading && !strip && (
        <span className="tools">
          {note.text && (
            <button type="button" onClick={props.onFile} aria-label={words.file} title={words.file}>
              {reached && <Glyph paths={FILE} />}
            </button>
          )}
          {note.text && (
            <button type="button" onClick={props.onTask} aria-label={words.task} title={words.task}>
              {reached && <Glyph paths={CHECK} />}
            </button>
          )}
          <button type="button" onClick={props.onDrop} aria-label={words.drop} title={words.drop}>
            ×
          </button>
        </span>
      )}
    </li>
  );
}
