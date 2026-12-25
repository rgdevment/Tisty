import { t } from "../locales";
import HereNote from "./HereNote";
import ProposalNote from "./ProposalNote";
import { type CardProps, type ProposalHands, useProposal } from "./useProposal";

/** What an assistant proposed, for the person alone to approve or discard: no plugin draws it, and none has to run. */
export default function ProposalAsk({
  hands,
  onRegister,
}: {
  hands: ProposalHands;
  onRegister?: () => void;
}) {
  const proposal = hands.props.doc.proposal;
  if (!proposal) return null;
  return (
    <>
      <ProposalNote
        proposal={proposal}
        onApprove={hands.takes ? () => hands.approve(proposal) : undefined}
        onApproveRegister={
          hands.takes && onRegister ? () => hands.approve(proposal, onRegister) : undefined
        }
        onDiscard={() => hands.discard(proposal)}
      />
      {!hands.takes && <p className="mt-3 text-[12.5px] text-hue-amber">{t("agentLockedActs")}</p>}
    </>
  );
}

/** What an assistant proposed, where no card of the document is drawn: it is still the person's to approve or discard. */
export function ProposalLeft({ card, went }: { card: CardProps; went: boolean }) {
  const hands = useProposal(card);
  const { doc } = card;
  if (!doc.proposal) return null;
  return (
    <div className="proposal-left">
      {went && <p className="px-3.5 text-[12.5px] text-soft">{t("agentProposalsOff")}</p>}
      {doc.here === "notAgreed" && (
        <HereNote
          here={doc.here}
          called={doc.called}
          rivals={doc.rivals}
          agreeing={doc.agreeing}
          onTake={hands.take}
          onAgree={hands.agree}
          onSettle={hands.settle}
        />
      )}
      <ProposalAsk hands={hands} />
    </div>
  );
}
