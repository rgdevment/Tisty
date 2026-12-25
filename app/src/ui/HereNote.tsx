import type { Agreeing, Here, NamedDoc } from "../agentDocs";
import { fill, t } from "../locales";
import Action from "./Action";
import ComparedLines from "./ComparedLines";
import Glyph from "./Glyph";

const HERE_SAID = {
  waiting: "agentHereWaiting",
  approvedWaiting: "agentHereApprovedWaiting",
  declined: "agentHereDeclined",
  notAgreed: "agentHereNotAgreed",
  placedByAgent: "agentHerePlacedByAgent",
  otherMemory: "agentHereOtherMemory",
  otherComputer: "agentHereOtherComputer",
  apart: "agentHereApart",
  contested: "agentHereContested",
  aside: "agentHereAside",
  newer: "agentHereNewer",
} as const;

// What keeps this computer from writing the document, and what the person can do about it here.
const HAND_SAID = {
  here: "agentHandHere",
  elsewhere: "agentHandElsewhere",
  agent: "agentHandAgent",
  earlier: "agentHandEarlier",
  outside: "agentHandOutside",
} as const;

// Approving takes in the words as they are now, so the person sees first what changed since the last approval and whose hand wrote it.
function Unagreed({ agreeing }: { agreeing: Agreeing }) {
  return (
    <div className="mt-1.5 text-ink">
      <p>{t(HAND_SAID[agreeing.hand])}</p>
      {agreeing.approved === "kept" ? (
        <ComparedLines
          lines={agreeing.lines}
          gone={t("agentProposalApproved")}
          came={t("agentAgreeNow")}
        />
      ) : (
        <p className="mt-1">
          {t(agreeing.approved === "never" ? "agentAgreeNever" : "agentAgreeElsewhere")}
        </p>
      )}
    </div>
  );
}

// Two documents often share a title, so each is named with whose it is.
export const docNamed = ({ title, of }: NamedDoc): string => {
  if (of.is === "mine") return fill("agentDocMine", title);
  if (of.is === "everyone") return fill("agentDocEveryone", title);
  return fill("agentDocOther", title, of.name);
};

const hereSaid = (
  here: Exclude<Here, "applied" | "away" | "hookWaiting" | "hookRegistered">,
  rivals: readonly NamedDoc[],
): string => {
  if (rivals.length === 0) return t(HERE_SAID[here]);
  const named = rivals.map(docNamed).join(", ");
  if (here === "aside") return fill("agentHereOtherRules", named);
  if (here === "waiting" || here === "approvedWaiting" || here === "contested")
    return fill("agentHereChoose", named);
  return t(HERE_SAID[here]);
};

const otherSaid = (choice: boolean, rivals: readonly NamedDoc[]): string => {
  const [only] = rivals;
  if (!choice || rivals.length > 1 || !only) return t("agentNotHere");
  return fill("agentRulesHere", docNamed(only));
};

export default function HereNote({
  here,
  called,
  rivals,
  agreeing,
  onTake,
  onAgree,
  onSettle,
}: {
  here: Here;
  called: NamedDoc;
  rivals: readonly NamedDoc[];
  agreeing?: Agreeing | null;
  onTake: (here: boolean) => void;
  onAgree: () => void;
  onSettle: () => void;
}) {
  if (here === "applied" || here === "away" || here === "hookWaiting" || here === "hookRegistered")
    return null;
  const waits = here === "waiting" || here === "approvedWaiting" || here === "contested";
  const choice = rivals.length > 0;
  const thisSaid =
    choice && here !== "declined" ? fill("agentRulesHere", docNamed(called)) : t("agentApplyHere");
  return (
    <div
      role="status"
      className="mt-3 flex gap-2 rounded-[10px] bg-hue-amber/10 px-3.5 py-2.5 text-[12.5px] text-hue-amber"
    >
      <Glyph name="alert" className="mt-0.5 h-[15px] w-[15px] shrink-0" />
      <div className="min-w-0">
        <p className="font-medium">{hereSaid(here, rivals)}</p>
        {here === "notAgreed" && agreeing && <Unagreed agreeing={agreeing} />}
        <div className="mt-2 flex flex-wrap gap-2">
          {(waits || here === "declined" || here === "aside") && (
            <Action glyph="done" label={thisSaid} onClick={() => onTake(true)} />
          )}
          {waits && (here !== "contested" || choice) && (
            <Action glyph="close" label={otherSaid(choice, rivals)} onClick={() => onTake(false)} />
          )}
          {here === "apart" && <Action glyph="done" label={t("agentSettle")} onClick={onSettle} />}
          {here === "notAgreed" && (
            <Action glyph="done" label={t("agentAgree")} onClick={onAgree} />
          )}
        </div>
      </div>
    </div>
  );
}
