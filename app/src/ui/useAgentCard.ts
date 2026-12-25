import type { Place } from "../agentDocs";
import { agentsTurn } from "../agentsSync";
import { useDeskActs } from "../desk";
import { fill } from "../locales";
import { keepTheirs } from "../skillReaders";
import { type CardProps, useProposal } from "./useProposal";

export type CardHands = ReturnType<typeof useAgentCard>;

export function useAgentCard(props: CardProps) {
  const { doc, editing, onEdit, onSettle } = props;
  const { papersChanged } = useDeskActs();
  const yes = useProposal(props);
  const { failed, done, reread, asked } = yes;
  return {
    ...yes,
    own: doc.kind === "memory",
    single: doc.places.length === 1 ? doc.places[0] : null,
    turnable: (place: Place) => !doc.folderOff && place.said.state !== "noConsent",
    theirs: (place: Place, keep: boolean) =>
      keep
        ? keepTheirs(place.at, true).catch(failed)
        : asked(fill("agentTheirsWriteSure", place.named, place.theirs?.unit ?? ""), () =>
            keepTheirs(place.at, false),
          ),
    before: () =>
      Promise.resolve(onSettle()).catch((problem) => {
        failed(problem);
        throw problem;
      }),
    written: () => {
      if (editing) onEdit(false);
      void Promise.resolve(reread()).then(papersChanged).catch(failed).finally(done);
    },
    turn: (place: Place) =>
      agentsTurn(place.assistant, place.said.state === "off")
        .then(done)
        .catch(failed),
  };
}
