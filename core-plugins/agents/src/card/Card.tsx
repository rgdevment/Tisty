import { useLayoutEffect } from "react";
import type { AgentPlace as Place } from "tisty-api";
import { touched } from "../facts";
import { fill, t } from "../locales";
import type { CardTold } from "../provisional";
import { skillChecks } from "../skillHead";
import { addLead } from "../tisty";
import Copies from "./Copies";
import Facts from "./Facts";
import Outside from "./Outside";
import { Action } from "./parts";
import { type Hands, useCard } from "./useCard";

interface Props {
  readonly told: CardTold;
  readonly turn: number;
  readonly permissions: readonly string[];
  readonly language: string;
  readonly onDrawn: () => void;
}

export interface Rights {
  readonly write: boolean;
  readonly hooks: boolean;
  readonly choose: boolean;
  readonly see: boolean;
  readonly copy: boolean;
}

const rightsOf = (told: CardTold, granted: readonly string[]): Rights => ({
  write: !told.locked && granted.includes("agents.write"),
  hooks: !told.locked && granted.includes("agents.hooks"),
  choose: !told.locked && granted.includes("agents.resolve"),
  see: granted.includes("agents.resolve"),
  copy: granted.includes("ui.copy"),
});

function Held({ place }: Readonly<{ place: Place }>) {
  return (
    <div className="mt-3 text-[12.5px] text-hue-amber">
      {(place.clash || place.heldBy.length === 0) && <p>{t("agentHeldClash")}</p>}
      {place.heldBy.length > 0 && <p>{fill("agentHeldSaid", place.heldBy.join(", "))}</p>}
    </div>
  );
}

function Unled({
  place,
  hands,
  onLead,
}: Readonly<{ place: Place; hands: Hands; onLead?: () => void }>) {
  return (
    <div className="mt-3 text-[12.5px] text-hue-amber">
      <p>{fill("agentUnledSaid", place.named)}</p>
      {onLead && (
        <div className="mt-2 flex">
          <Action
            glyph="refresh"
            label={t("agentsLeadAgain")}
            disabled={hands.busy}
            onClick={onLead}
          />
        </div>
      )}
    </div>
  );
}

export default function Card({ told, turn, permissions, onDrawn }: Props) {
  const { read, settled, trouble, hands } = useCard(told.doc, turn);
  const rights = rightsOf(told, permissions);
  useLayoutEffect(() => {
    if (settled) onDrawn();
  });
  if (!read) {
    const boxed = told.rowsAbove ? "rounded-b-[10px] bg-desk px-3.5" : "";
    return trouble ? <p className={`py-2 text-[12.5px] text-urgent ${boxed}`}>{trouble}</p> : null;
  }
  const { doc, body, meter } = read;
  const states = (state: Place["said"]["state"]) =>
    doc.places.filter((one) => one.said.state === state);
  return (
    <section aria-label={t("agentCard")} className="flow-root">
      <Facts
        key={told.doc}
        id={told.doc}
        read={read}
        rights={rights}
        hands={hands}
        goesOn={told.rowsAbove}
      />
      {trouble && (
        <p role="alert" className="mt-3 text-[12.5px] text-urgent">
          {trouble}
        </p>
      )}
      {states("fronted").length > 0 && (
        <p className="mt-3 text-[12.5px] text-soft">{t("agentFrontedSaid")}</p>
      )}
      {states("held")
        .filter((one) => !one.theirs)
        .map((one) => (
          <Held key={one.at} place={one} />
        ))}
      {states("unled").map((one) => (
        <Unled
          key={one.at}
          place={one}
          hands={hands}
          onLead={rights.write ? () => void hands.ask(addLead) : undefined}
        />
      ))}
      {doc.places.filter(touched).map((one) => (
        <Outside
          key={`${told.doc}:${one.at}`}
          id={told.doc}
          turn={turn}
          doc={doc}
          place={one}
          rights={rights}
          hands={hands}
        />
      ))}
      {doc.kind === "skill" && (
        <div className="mt-3 text-[12.5px] text-hue-amber empty:hidden">
          {skillChecks(doc, body, doc.here === "other-computer" ? undefined : meter).map((one) => (
            <p key={one}>{one}</p>
          ))}
        </div>
      )}
      <Copies key={`copies:${told.doc}`} id={told.doc} read={read} rights={rights} hands={hands} />
    </section>
  );
}
