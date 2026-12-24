import type { ReactNode } from "react";
import { type AgentDoc, type Place, type Said, touched } from "../agentDocs";
import { skillOf } from "../agentFronts";
import { fill, t } from "../locales";
import { useMinute } from "../today";
import Action from "./Action";
import { AgentFacts, Link, LinkedFact } from "./AgentCardParts";
import { syncsOf } from "./agentFile";
import { fileSide, tistySide } from "./agentSides";
import { bringWord, reachesOthers } from "./FileChoice";
import Glyph from "./Glyph";
import { HookSeatFacts } from "./HookSeats";
import OriginalEntries from "./OriginalEntries";
import RuleCopies from "./RuleCopies";
import { SkillChecks } from "./SkillUse";
import type { CardHands } from "./useAgentCard";
import type { CardProps } from "./useProposal";

const SAID_OF: Partial<Record<Said["state"], "agentBothSaid" | "agentUnprovenSaid">> = {
  both: "agentBothSaid",
  unproven: "agentUnprovenSaid",
};

function Sides({ wrote, place }: { wrote: AgentDoc["wrote"]; place: Place }) {
  const minute = useMinute();
  const tisty = tistySide(wrote, minute);
  return (
    <ul className="mt-0.5">
      {tisty && <li>{tisty}</li>}
      <li>{fileSide(place, minute)}</li>
    </ul>
  );
}

function Outside({ hands, outside }: { hands: CardHands; outside: Place }) {
  const said = outside.said;
  const differ = (outside.lines ?? []).filter((line) => line.side !== "same").length;
  const word = bringWord(outside, hands.takes);
  const chosen = () => {
    if (reachesOthers(hands.props.doc)) void hands.show(outside);
    else if (word === "agentKeepFile") void hands.keepFile(outside);
    else void hands.bring(outside);
  };
  return (
    <div
      role="alert"
      className="mt-3 flex gap-2 rounded-[10px] bg-hue-amber/10 px-3.5 py-2.5 text-[12.5px] text-hue-amber"
    >
      <Glyph name="alert" className="mt-0.5 h-[15px] w-[15px] shrink-0" />
      <div className="min-w-0">
        <p className="font-medium">{t(SAID_OF[said.state] ?? "agentOutsideSaid")}</p>
        <p className="mt-0.5">{fill("agentOutsideWhere", outside.at)}</p>
        {said.state === "both" && <Sides wrote={hands.props.doc.wrote} place={outside} />}
        {differ > 0 && <p className="mt-0.5">{fill("agentOutsideLines", String(differ))}</p>}
        <div className="mt-2 flex flex-wrap gap-2">
          {word && <Action glyph="download" label={t(word)} onClick={chosen} />}
          {!hands.own && hands.takes && (
            <Action
              glyph="upload"
              label={t("agentOverwrite")}
              onClick={() => hands.overwrite(outside)}
            />
          )}
          {!(said.state === "outside" && said.gone) && (
            <Action glyph="view" label={t("agentSeeFile")} onClick={() => hands.show(outside)} />
          )}
        </div>
      </div>
    </div>
  );
}

function Files({ hands }: { hands: CardHands }) {
  const { doc } = hands.props;
  return (
    <>
      {doc.places.some((one) => one.said.state === "fronted") && (
        <p className="mt-3 text-[12.5px] text-soft">{t("agentFrontedSaid")}</p>
      )}
      {doc.places
        .filter((one) => one.said.state === "held" && !one.theirs)
        .map((one) => (
          <div key={one.at} className="mt-3 text-[12.5px] text-hue-amber">
            {(one.clash || one.heldBy.length === 0) && <p>{t("agentHeldClash")}</p>}
            {one.heldBy.length > 0 && <p>{fill("agentHeldSaid", one.heldBy.join(", "))}</p>}
          </div>
        ))}
      {doc.places
        .filter((one) => one.said.state === "unled")
        .map((one) => (
          <div key={one.at} className="mt-3 text-[12.5px] text-hue-amber">
            <p>{fill("agentUnledSaid", one.named)}</p>
            <div className="mt-2 flex">
              <Action glyph="refresh" label={t("agentsLeadAgain")} onClick={hands.lead} />
            </div>
          </div>
        ))}
      {doc.places.filter(touched).map((outside) => (
        <Outside key={outside.at} hands={hands} outside={outside} />
      ))}
    </>
  );
}

interface Facts {
  readonly card: CardProps;
  readonly hands: CardHands;
  readonly body: string;
  readonly seated: boolean;
  readonly onEarlier?: () => void;
  readonly onWhom?: (toAll: boolean) => void;
  readonly onWhen?: () => void;
  readonly children: ReactNode;
}

/** What Tisty itself says of a document of the agents where no plugin shows their folder; `NativeNotes` goes on below. */
export function NativeFacts(props: Facts) {
  const { card, hands, body, seated, onEarlier, onWhom, onWhen, children } = props;
  const { doc } = card;
  return (
    <AgentFacts
      doc={doc}
      body={body}
      onEarlier={onEarlier}
      onError={hands.failed}
      onTurn={hands.turnable}
      turn={hands.turn}
      onWhom={onWhom}
      onWhen={onWhen}
    >
      {doc.kind === "hook" && (
        <>
          <HookSeatFacts
            key={card.file}
            file={card.file}
            again={`${doc.here}:${doc.print}`}
            writable={seated}
            fallback={syncsOf(doc)}
          />
          <OriginalEntries file={card.file} again={`${doc.here}:${doc.print}`} writable={seated} />
        </>
      )}
      {doc.kind === "skill" && doc.here === "applied" && seated && !card.locked && (
        <LinkedFact label={t("agentHookSeatHere")} value={t("agentSkillApplied")}>
          <Link label={t("agentSkillLeave")} onClick={hands.leave} />
        </LinkedFact>
      )}
      {children}
    </AgentFacts>
  );
}

export function NativeNotes({ hands, body }: { hands: CardHands; body: string }) {
  const { doc, file } = hands.props;
  return (
    <>
      <Files hands={hands} />
      {skillOf(doc, body) && <SkillChecks doc={doc} body={body} />}
      <RuleCopies doc={doc} file={file} body={body} failed={hands.failed} />
    </>
  );
}
