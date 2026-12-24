import { useEffect, useState } from "react";
import type {
  AgentDoc,
  AgentHand as Hand,
  AgentLine as Line,
  AgentPlace as Place,
  AgentWrote as Wrote,
} from "tisty-api";
import { stamped } from "../format";
import { fill, t, type Word } from "../locales";
import { fileSaid } from "../places";
import { whyUnread } from "../refusals";
import { diffOf, fileOf, keep } from "../tisty";
import type { Rights } from "./Card";
import Lines from "./Lines";
import { Action, Notice } from "./parts";
import type { Hands } from "./useCard";
import { useFold } from "./useFold";

const HAND: Record<Exclude<Hand, "agent">, Word> = {
  here: "agentSideHere",
  elsewhere: "agentSideElsewhere",
  earlier: "agentSideEarlier",
  outside: "agentSideUnknown",
};

const when = (who: string, at: string | null): string =>
  at ? fill("agentSideWhen", who, stamped(at)) : who;

const tistySide = (wrote: Wrote | null | undefined): string | null => {
  if (!wrote) return null;
  const who =
    wrote.hand === "agent"
      ? fill("agentSideAgent", wrote.via ?? t("anAssistant"))
      : t(HAND[wrote.hand]);
  return fill("agentSideTisty", when(who, wrote.at));
};

const fileSide = (place: Place): string =>
  fill("agentSideFile", when(t("agentSideOutside"), place.changedAt));

const TITLE = { both: "agentBothSaid", unproven: "agentUnprovenSaid" } as const;

const reachesOthers = (doc: AgentDoc): boolean => doc.level === "global" || doc.places.length > 1;

const bringWord = (place: Place): "agentBring" | "agentKeepFile" | null => {
  if (place.state.kind === "outside" && place.state.mine) return "agentBring";
  return place.state.kind === "both" && place.shared === 1 ? "agentKeepFile" : null;
};

function Seen({
  lines,
  gone,
  came,
  unseen,
  whole,
  onWhole,
}: Readonly<{
  lines: readonly Line[];
  gone: string;
  came: string;
  unseen: string | null;
  whole: string | null;
  onWhole: (whole: boolean) => void;
}>) {
  const tab = (on: boolean, word: Word, pick: () => void) => (
    <button
      type="button"
      aria-pressed={on}
      onClick={pick}
      className={`rounded-md px-2.5 py-1 text-[12.5px] ${on ? "bg-hover text-ink" : "text-faint hover:text-ink"}`}
    >
      {t(word)}
    </button>
  );
  return (
    <div className="mt-2 rounded-[10px] bg-sheet px-3 pt-2 pb-3">
      <div className="flex gap-1">
        {tab(whole === null, "agentChoiceDiff", () => onWhole(false))}
        {tab(whole !== null, "agentChoiceWhole", () => onWhole(true))}
      </div>
      {whole === null && unseen && <p className="mt-2 text-[12.5px] text-soft">{unseen}</p>}
      {whole === null && !unseen && <Lines lines={lines} gone={gone} came={came} />}
      {whole !== null && (
        <pre className="scroller mt-2 max-h-80 overflow-auto rounded-[10px] border border-hair px-3 py-2 font-mono text-[12.5px] leading-relaxed whitespace-pre-wrap text-ink [overflow-wrap:anywhere]">
          {whole}
        </pre>
      )}
    </div>
  );
}

export default function Outside({
  id,
  turn,
  doc,
  place,
  rights,
  hands,
}: Readonly<{
  id: string;
  turn: number;
  doc: AgentDoc;
  place: Place;
  rights: Rights;
  hands: Hands;
}>) {
  const [lines, setLines] = useState<readonly Line[] | null>(null);
  const [cut, setCut] = useState(false);
  const [unseen, setUnseen] = useState<string | null>(null);
  const fold = useFold<true>();
  const open = fold.open !== null;
  const [whole, setWhole] = useState<string | null>(null);
  const { state, path } = place;
  const gone = state.kind === "outside" && state.gone;
  const { see } = rights;
  useEffect(() => {
    if (!see) return;
    let live = true;
    setWhole(null);
    diffOf(id, path)
      .then((found) => {
        if (!live) return;
        setLines(found.items);
        setCut(found.more);
        setUnseen(null);
      })
      .catch((why) => {
        if (!live) return;
        setLines(null);
        setCut(false);
        setUnseen(whyUnread(why));
      });
    return () => {
      live = false;
    };
  }, [id, path, see, gone, turn, place.changedAt, doc.print]);
  const both = state.kind === "both";
  const differ = (lines ?? []).filter((one) => one.side !== "same").length;
  const brings = rights.choose ? bringWord(place) : null;
  const unseenWhole = cut && reachesOthers(doc);
  const word = unseenWhole ? null : brings;
  const showWhole = (on: boolean) => {
    if (!on) return setWhole(null);
    fileOf(id, path)
      .then((body) => setWhole(body.text))
      .catch(hands.unread);
  };
  return (
    <Notice
      urgent
      title={t(
        state.kind === "both" || state.kind === "unproven" ? TITLE[state.kind] : "agentOutsideSaid",
      )}
    >
      <p className="mt-0.5">{fill("agentOutsideWhere", fileSaid(path))}</p>
      {both && (
        <ul className="mt-0.5">
          {doc.wrote && <li>{tistySide(doc.wrote)}</li>}
          <li>{fileSide(place)}</li>
        </ul>
      )}
      {differ > 0 && <p className="mt-0.5">{fill("agentOutsideLines", String(differ))}</p>}
      {cut && (
        <p className="mt-0.5">{t(brings && unseenWhole ? "agentBringCut" : "agentDiffCut")}</p>
      )}
      <div className="mt-2 flex flex-wrap gap-2">
        {word && (
          <Action
            glyph="download"
            label={t(word)}
            disabled={hands.busy}
            onClick={() => void hands.ask(() => keep(id, path, "file"))}
          />
        )}
        {rights.choose && doc.kind !== "memory" && (
          <Action
            glyph="upload"
            label={t("agentOverwrite")}
            disabled={hands.busy}
            onClick={() => void hands.ask(() => keep(id, path, "tisty"))}
          />
        )}
        {see && !gone && (
          <Action
            glyph="view"
            label={t(open ? "agentHideFile" : "agentSeeFile")}
            expanded={open}
            opener={fold.opener}
            onClick={() => (open ? fold.close() : fold.setOpen(true))}
          />
        )}
      </div>
      {open && !gone && (
        <Seen
          lines={lines ?? []}
          gone={(both && tistySide(doc.wrote)) || t("agentsInTisty")}
          came={both ? fileSide(place) : t("agentsInFile")}
          unseen={unseen}
          whole={whole}
          onWhole={showWhole}
        />
      )}
    </Notice>
  );
}
