import { useEffect, useRef } from "react";
import {
  type AgentDoc,
  agentAgree,
  agentApprove,
  agentDiscard,
  agentSettle,
  agentTake,
  type Proposal,
} from "../agentDocs";
import { AGENTS_CHANGED } from "../agentsSync";
import { useDeskActs } from "../desk";
import { t } from "../locales";
import { saidPlainly } from "../refusal";
import { sure } from "../sure";

export interface CardProps {
  readonly doc: AgentDoc;
  readonly file: string;
  readonly editing: boolean;
  readonly locked: boolean;
  readonly onEdit: (editing: boolean) => void;
  readonly onSettle: () => Promise<void>;
  readonly onTaken: () => Promise<void>;
  readonly onError: (said: string) => void;
  readonly id?: string;
  readonly onKeep?: () => Promise<unknown> | undefined;
}

export type ProposalHands = ReturnType<typeof useProposal>;

interface Opened {
  readonly doc: AgentDoc | null;
  readonly editing: boolean;
  readonly onEdit: (editing: boolean) => void;
}

interface Page {
  readonly locked: boolean;
  readonly flush: () => Promise<unknown> | undefined;
  readonly held: { readonly current: unknown };
  readonly reread: (file: string) => Promise<void>;
  readonly onError: (said: string) => void;
}

interface Paper {
  readonly id: string;
  readonly file: string;
}

export const cardFor = (agent: Opened, paper: Paper | undefined, page: Page): CardProps | null =>
  agent.doc && paper
    ? {
        doc: agent.doc,
        file: paper.file,
        id: paper.id,
        onKeep: page.flush,
        editing: agent.editing,
        locked: page.locked,
        onEdit: agent.onEdit,
        onSettle: async () => {
          await page.flush();
          if (page.held.current) return Promise.reject({ code: "unsavedStays" });
        },
        onTaken: () => page.reread(paper.file),
        onError: page.onError,
      }
    : null;

/** What the person says yes or no to over a document of the agents. Tisty's own, so it takes nothing of any plugin. */
export function useProposal(props: CardProps) {
  const { doc, file, editing, locked, onEdit, onSettle, onTaken, onError } = props;
  const { papersChanged } = useDeskActs();
  const showing = useRef<string | null>(file);
  useEffect(() => {
    showing.current = file;
    return () => {
      showing.current = null;
    };
  }, [file]);
  const failed = (e: unknown) => onError(saidPlainly(e));
  const done = () => window.dispatchEvent(new Event(AGENTS_CHANGED));
  const settled = () => {
    if (editing) onEdit(false);
    return Promise.resolve(onSettle());
  };
  const reread = () => (showing.current === file ? onTaken() : undefined);
  const asked = (said: string, then: () => Promise<unknown>) =>
    sure(said)
      .then((yes) => (yes ? then() : undefined))
      .catch(failed);
  const settling = useRef(false);
  // The card stays up while an answer is saved, and a second one would be refused as an old proposal.
  const answer = (said: string, then: () => Promise<unknown>) =>
    settling.current
      ? Promise.resolve()
      : asked(said, () => {
          settling.current = true;
          return then().finally(() => {
            settling.current = false;
          });
        });
  return {
    props,
    takes: !locked,
    failed,
    done,
    settled,
    reread,
    asked,
    take: (here: boolean) => agentTake(file, here).then(done).catch(failed),
    settle: () =>
      settled()
        .then(() => agentSettle(file))
        .then(reread)
        .catch(failed)
        .finally(done),
    agree: () =>
      asked(t("agentAgreeSure"), () =>
        settled()
          .then(() => agentAgree(file, doc.print))
          .finally(done),
      ),
    approve: (proposal: Proposal, then?: () => void) =>
      answer(t(proposal.against ? "agentApproveSureHook" : "agentApproveSure"), () =>
        settled()
          .then(() => agentApprove(file, proposal.print, doc.print))
          .then(reread)
          .then(papersChanged)
          .then(then)
          .finally(done),
      ),
    discard: (proposal: Proposal) =>
      answer(t("agentDiscardSure"), () => agentDiscard(file, proposal.print).finally(done)),
  };
}
