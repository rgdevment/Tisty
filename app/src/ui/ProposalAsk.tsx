import { t } from "../locales";
import { HereNote } from "./AgentCardParts";
import AgentProposal from "./AgentProposal";
import { type AgentShelf, type CardHands, type CardProps, useAgentCard } from "./useAgentCard";

/** What an assistant proposed, for the person alone to approve or discard: no plugin draws it, and none has to run. */
export default function ProposalAsk({
  hands,
  onRegister,
}: {
  hands: CardHands;
  onRegister?: () => void;
}) {
  const proposal = hands.props.doc.proposal;
  if (!proposal) return null;
  return (
    <>
      <AgentProposal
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

/** What an assistant proposed before the person turned Agents off, which is still theirs to approve or discard. */
export function ProposalLeft({ card, shelf }: { card: CardProps; shelf: AgentShelf }) {
  const hands = useAgentCard(card, shelf);
  const { doc } = card;
  if (!doc.proposal) return null;
  return (
    <div className="lent-above">
      <p className="px-3.5 text-[12.5px] text-soft">{t("agentProposalsOff")}</p>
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
