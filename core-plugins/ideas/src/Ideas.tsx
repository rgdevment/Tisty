import { useCallback, useEffect, useRef, useState } from "react";
import type { DocCard, SheetChangedArgs, TistyMethods } from "tisty-api";
import {
  type Among,
  added,
  amongOf,
  bornHeading,
  type Change,
  dropped,
  introOf,
  type Note,
  notesOf,
  ordered,
  rewritten,
  shifted,
} from "./board";
import { call, open, Refused } from "./bridge";
import Dialog from "./Dialog";
import FileIdea from "./FileIdea";
import { type Keeper, keeper, type Sheet, type To } from "./keeping";
import { countSaid, latestOf, markedBy, markOf, stamped, type Why, whyOf } from "./marks";
import Sticky from "./Sticky";
import { useLift } from "./useLift";
import { useSent } from "./useSent";
import { useSlides } from "./useSlides";
import { useTasks } from "./useTasks";
import { filled, type Words, whyNot } from "./words";

async function everyDoc(): Promise<readonly DocCard[]> {
  const found: DocCard[] = [];
  let after: string | null = null;
  do {
    const said: TistyMethods["docs.list"]["value"] = await call(
      "docs.list",
      after ? { after } : {},
    );
    found.push(...said.items);
    after = said.next;
  } while (after);
  return found;
}

// A mark another computer lifted first is as good as lifted here.
const unlessGone = (why: unknown) => {
  if (!(why instanceof Refused) || why.message !== "missing") throw why;
};

function Reason({ why: { before, to, after } }: { readonly why: Why }) {
  const at = to?.at;
  return (
    <p className="why">
      ◆ {before}
      {at ? (
        <button type="button" onClick={() => void open(at)}>
          {to.name}
        </button>
      ) : (
        to?.name
      )}
      {after}
    </p>
  );
}

interface Props {
  readonly sheet: SheetChangedArgs;
  // Grows each time Tisty says the document moved.
  readonly turn: number;
  readonly words: Words;
  readonly language: string;
  readonly readsTasks: boolean;
}

export default function Ideas({ sheet, turn, words, language, readsTasks }: Props) {
  const id = sheet.doc ?? "";
  const [kept, setKept] = useState<Sheet | null>(null);
  const reading = !sheet.writable || kept?.doc.body.cut === true;
  const [trouble, setTrouble] = useState<string | null>(null);
  const [docs, setDocs] = useState<readonly DocCard[] | null>(null);
  const [filing, setFiling] = useState<Note | null>(null);
  const [asking, setAsking] = useState(false);
  const [fresh, setFresh] = useState<string | null>(null);
  const [sent, send] = useSent();
  const keep = useRef<Keeper | null>(null);
  const wall = useRef<HTMLUListElement>(null);
  const said = useRef(words);
  said.current = words;

  useEffect(() => {
    let read = false;
    const shown = (sheet: Sheet) => {
      if (!read) setTrouble(null);
      read = true;
      setKept(sheet);
    };
    const mine = keeper(id, shown, (why) =>
      setTrouble(whyNot(said.current, why, read ? said.current.unkept : said.current.lost)),
    );
    keep.current = mine;
    const leaving = () => void mine.flush();
    window.addEventListener("blur", leaving);
    void mine.look();
    return () => {
      window.removeEventListener("blur", leaving);
      void mine.flush();
    };
  }, [id]);
  useEffect(() => {
    if (turn > 0) void keep.current?.look();
  }, [turn]);

  const marks = kept?.doc.ideasFlagged ?? [];
  const wantsDocs = filing !== null || marks.length > 0;
  useEffect(() => {
    if (!wantsDocs) return;
    everyDoc().then(setDocs, () => setDocs(null));
  }, [wantsDocs]);
  const tasks = useTasks(marks, readsTasks);

  const change = useCallback((made: Change) => {
    setTrouble(null);
    keep.current?.change(made);
  }, []);
  const failed = (why: unknown) => setTrouble(whyNot(words, why));

  const body = kept?.body ?? "";
  const notes = notesOf(body);
  const marked = notes.filter((note) => markOf(marks, note));
  const waiting = marks.filter((one) => marked.some((note) => markOf([one], note)));
  const latest = latestOf(waiting);
  const among = amongOf(notes);
  const newest = notes
    .map((note, at) => ({
      note,
      among: among[at],
      nth: notes.slice(0, at).filter((one) => one.heading === note.heading).length,
    }))
    .reverse();

  const moved = (from: number, to: number) => {
    if (from === to || to < 0 || to >= newest.length) return;
    change(
      ordered(
        shifted(newest, from, to)
          .map(({ note }) => note)
          .reverse(),
      ),
    );
  };
  const { lifted, lift } = useLift(moved);
  useSlides(wall, newest.map(({ note, nth }) => `${note.heading}#${nth}`).join("|"));

  const unmark = async (gone: readonly Note[]) => {
    for (const { heading, text } of gone)
      await call("docs.unflag", { doc: id, heading, text }).catch(unlessGone);
    await keep.current?.look();
  };
  const dropMarked = async (gone: readonly Note[], among?: Among) => {
    for (const note of gone) change(dropped(note, among));
    await keep.current?.flush();
    await unmark(gone);
  };
  const carry = async (note: Note, to: To, where = "") => {
    setFiling(null);
    setTrouble(null);
    const made = await keep.current?.move(note.heading, note.text, to);
    if (!made) return;
    if (!made.removed) setTrouble(words.stayed);
    if (to.kind === "task")
      send({
        text: filled(words.madeTask, made.title || note.text),
        action: words.seeTask,
        open: () => void open({ kind: "task", id: made.id }),
      });
    else
      send({
        text: filled(words.filedIn, where),
        action: words.openDoc,
        open: () => void open({ kind: "doc", id: made.id }),
      });
  };
  const run = (work: Promise<unknown>) => void work.catch(failed);

  const alert = trouble && (
    <p role="alert" className="trouble">
      {trouble}
    </p>
  );
  if (!kept) return alert && <main>{alert}</main>;
  const intro = introOf(body);
  return (
    <main>
      <header>
        <h1>{kept.doc.title || words.ideas}</h1>
        {!reading && (
          <button
            type="button"
            className="link"
            onClick={() => {
              const heading = bornHeading(body, new Date());
              setFresh(`${heading}#${notes.filter((one) => one.heading === heading).length}`);
              change(added({ heading, text: "" }));
            }}
          >
            {words.add}
          </button>
        )}
      </header>
      {sent && (
        <p role="status" className="sent">
          <span>{sent.text}</span>
          <button type="button" onClick={sent.open}>
            {sent.action}
          </button>
        </p>
      )}
      {alert}
      {marked.length > 0 && (
        <div className="bar">
          <span className="who">
            <span aria-hidden="true">◆ </span>
            {countSaid(waiting, words)}
          </span>
          {latest && <span className="at">{stamped(latest, language)}</span>}
          {!reading && (
            <>
              <button
                type="button"
                className="risky"
                onClick={() => (marked.length > 1 ? setAsking(true) : run(dropMarked(marked)))}
              >
                {marked.length === 1 ? words.dropIt : filled(words.dropAll, marked.length)}
              </button>
              <button type="button" onClick={() => run(unmark(marked))}>
                {marked.length === 1 ? words.unmark : filled(words.unmarkAll, marked.length)}
              </button>
            </>
          )}
        </div>
      )}
      {intro && <p className="intro">{intro}</p>}
      {notes.length === 0 ? (
        <p className="none">{words.none}</p>
      ) : (
        <ul ref={wall} className="wall">
          {newest.map(({ note, among, nth }, shown) => {
            const mark = markOf(marks, note);
            const key = `${note.heading}#${nth}`;
            return (
              <Sticky
                key={key}
                note={note}
                nth={nth}
                shown={shown}
                words={words}
                language={language}
                reading={reading}
                focused={fresh === key}
                lift={lifted?.from === shown ? lifted : null}
                target={lifted !== null && lifted.from !== shown && lifted.over === shown}
                by={mark && markedBy(mark.mark, words)}
                strip={
                  mark && (
                    <div className="mark">
                      <Reason why={whyOf(mark, { notes, docs, tasks }, words)} />
                      {mark.mark.said && <p className="said">{mark.mark.said}</p>}
                      {!reading && (
                        <span>
                          <button
                            type="button"
                            className="risky"
                            onClick={() => run(dropMarked([note], among))}
                          >
                            {words.dropIt}
                          </button>
                          <button type="button" onClick={() => run(unmark([note]))}>
                            {words.unmark}
                          </button>
                        </span>
                      )}
                    </div>
                  )
                }
                onLift={(x, y) => lift(shown, x, y)}
                onMove={(by) => moved(shown, shown + by)}
                onText={(text) => change(rewritten(note, text, among))}
                onLeft={(text) => {
                  setFresh(null);
                  if (!text && fresh === key) change(dropped(note, among));
                  else if (text !== note.text) change(rewritten(note, text, among));
                }}
                onDrop={() => change(dropped(note, among))}
                onFile={() => setFiling(note)}
                onTask={() => run(carry(note, { kind: "task" }))}
              />
            );
          })}
        </ul>
      )}
      {filing && (
        <FileIdea
          idea={filing.text}
          docs={(docs ?? []).filter((one) => one.id !== id)}
          words={words}
          onClose={() => setFiling(null)}
          onToday={() => run(carry(filing, { kind: "diary" }, words.today))}
          onDoc={(doc) =>
            run(carry(filing, { kind: "doc", to: doc.id }, doc.title || words.untitled))
          }
        />
      )}
      {asking && (
        <Dialog title={filled(words.sure, marked.length)} onClose={() => setAsking(false)}>
          <ul className="listed">
            {marked.map((one) => (
              <li key={one.heading + one.text}>«{one.text}»</li>
            ))}
          </ul>
          <div className="answers">
            <button type="button" onClick={() => setAsking(false)}>
              {words.cancel}
            </button>
            <button
              type="button"
              className="risky"
              onClick={() => {
                setAsking(false);
                run(dropMarked(marked));
              }}
            >
              {filled(words.dropAll, marked.length)}
            </button>
          </div>
        </Dialog>
      )}
    </main>
  );
}
