import { useEffect, useState } from "react";
import { agentBring, agentHeld, agentLeave, type Place } from "../agentDocs";
import { agentsKeep, agentsLead, agentsTurn } from "../agentsSync";
import { useDeskActs } from "../desk";
import { fill } from "../locales";
import { keepTheirs } from "../skillReaders";
import type { Shown } from "./AgentCardParts";
import { type CardProps, useProposal } from "./useProposal";

export type CardHands = ReturnType<typeof useAgentCard>;

type Kept<T> = { file: string; one: T } | null;

// Held above the card and the buttons under the words, and dropped as soon as another file opens.
export function useAgentShelf(file: string | null) {
  const [shown, setShown] = useState<Kept<Shown>>(null);
  useEffect(() => {
    setShown(null);
  }, [file]);
  return {
    shown: shown && shown.file === file ? shown.one : null,
    setShown: (one: Shown | null) => setShown(one && file ? { file, one } : null),
  };
}

export type AgentShelf = ReturnType<typeof useAgentShelf>;

export function useAgentCard(props: CardProps, shelf: AgentShelf) {
  const { doc, file, editing, onEdit, onSettle } = props;
  const { shown, setShown } = shelf;
  const single = doc.places.length === 1 ? doc.places[0] : null;
  const { papersChanged } = useDeskActs();
  const yes = useProposal(props);
  const { failed, done, settled, reread, asked } = yes;
  const show = (place: Place) =>
    agentHeld(file, place.at, null)
      .then((text) => setShown({ place, text }))
      .catch(failed);
  const bring = (place: Place) =>
    settled()
      .then(() => agentBring(file, place.at, doc.print, place.filePrint ?? null))
      .then(reread)
      .then(papersChanged)
      .catch(failed)
      .finally(done);
  return {
    ...yes,
    own: doc.kind === "memory",
    single,
    shown,
    turnable: (place: Place) => !doc.folderOff && place.said.state !== "noConsent",
    show,
    bring,
    closeFile: () => setShown(null),
    overwrite: (place: Place) =>
      asked(fill("agentOverwriteSure", place.at), () => agentsKeep(place.at, true).then(done)),
    keepFile: (place: Place) => asked(fill("agentKeepFileSure", place.at), () => bring(place)),
    leave: () =>
      asked(fill("agentSkillLeaveSure", doc.label), () => agentLeave(file).finally(done)),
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
    lead: () => agentsLead().then(done).catch(failed),
    turn: (place: Place) =>
      agentsTurn(place.assistant, place.said.state === "off")
        .then(done)
        .catch(failed),
  };
}
