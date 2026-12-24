import { useState } from "react";
import type { AgentDoc, AgentBackup as Backup, AgentPlace as Place } from "tisty-api";
import { fill, t } from "../locales";
import { fileOf, putBack } from "../tisty";
import { weigh } from "../weigh";
import type { Rights } from "./Card";
import { Link } from "./parts";
import type { Hands } from "./useCard";

const factsOf = (one: Backup): string =>
  [
    one.pinned ? t("agentCopyFirst") : fill("agentCopyNumber", String(one.copy)),
    weigh(one.bytes),
    one.pinned && t("agentCopyStays"),
  ]
    .filter(Boolean)
    .join(" · ");

const newestFirst = (one: Backup, two: Backup): number =>
  Number(one.pinned) - Number(two.pinned) || two.copy - one.copy;

function KeptRow({
  id,
  place,
  one,
  returns,
  hands,
}: Readonly<{ id: string; place: Place; one: Backup; returns: boolean; hands: Hands }>) {
  const [text, setText] = useState<string | null>(null);
  const turn = () => {
    if (text !== null) return setText(null);
    fileOf(id, place.path, one.copy)
      .then((body) => setText(body.text))
      .catch(hands.unread);
  };
  return (
    <li className="border-b border-hair py-1.5 last:border-b-0">
      <div className="flex flex-wrap items-baseline gap-x-3">
        <span className="min-w-0 flex-1 text-ink">{factsOf(one)}</span>
        <Link label={t("agentSee")} expanded={text !== null} onClick={turn} />
        {returns && (
          <Link
            label={t("agentCopyBack")}
            disabled={hands.busy}
            onClick={() => void hands.ask(() => putBack(id, place.path, one.copy))}
          />
        )}
      </div>
      {text !== null && (
        <pre className="scroller mt-1.5 mb-1 max-h-64 overflow-auto rounded-[10px] border border-hair px-3 py-2 font-mono text-[12.5px] leading-relaxed whitespace-pre-wrap text-ink [overflow-wrap:anywhere]">
          {text}
        </pre>
      )}
    </li>
  );
}

export default function KeptCopies({
  id,
  doc,
  place,
  rights,
  hands,
}: Readonly<{ id: string; doc: AgentDoc; place: Place; rights: Rights; hands: Hands }>) {
  return (
    <ul className="my-1.5 list-none rounded-[10px] border border-line bg-sheet px-3 py-0.5 text-left text-[12.5px]">
      {[...place.copies].sort(newestFirst).map((one) => (
        <KeptRow
          key={one.copy}
          id={id}
          place={place}
          one={one}
          returns={rights.choose && doc.kind !== "memory"}
          hands={hands}
        />
      ))}
    </ul>
  );
}
