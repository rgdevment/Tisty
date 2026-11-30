import { useState } from "react";
import type { AgentDoc } from "../agentDocs";
import { ASSISTANTS, type CopyPlan, ruleCopy, ruleCopyPlan } from "../agentsSync";
import { copied } from "../core";
import { unfronted } from "../front";
import { fill, t } from "../locales";
import { Action } from "./AgentCardParts";

interface Props {
  readonly doc: AgentDoc;
  readonly file: string;
  readonly body: string;
  readonly failed: (e: unknown) => void;
}

interface Asked {
  readonly to: string;
  readonly plan: CopyPlan;
}

const named = (id: string): string => ASSISTANTS.find(([one]) => one === id)?.[1] ?? id;

function CopyPreview({
  asked,
  onAdd,
  onCancel,
}: Readonly<{ asked: Asked; onAdd: () => void; onCancel: () => void }>) {
  const { plan } = asked;
  if (plan.outside)
    return (
      <p role="status" className="mt-1.5 text-soft">
        {fill("agentCopyOutside", plan.path)}
      </p>
    );
  if (plan.already)
    return (
      <p role="status" className="mt-1.5 text-soft">
        {fill("agentCopyAlready", plan.path)}
      </p>
    );
  return (
    <div className="mt-2 rounded-md bg-desk px-2.5 py-2">
      <p>{fill(plan.made ? "agentCopyWillMake" : "agentCopyWillAdd", plan.path)}</p>
      <pre className="mt-1.5 max-h-48 overflow-auto whitespace-pre-wrap font-mono text-[11.5px]">
        {plan.adds}
      </pre>
      <p className="mt-1.5 text-[11.5px] text-soft">{t("agentCopyAgainNote")}</p>
      <div className="mt-2 flex gap-2">
        <Action glyph="copy" label={fill("agentCopyAdd", named(asked.to))} onClick={onAdd} />
        <button type="button" onClick={onCancel} className="px-2.5 py-1 text-soft hover:text-ink">
          {t("cancel")}
        </button>
      </div>
    </div>
  );
}

export default function RuleCopies({ doc, file, body, failed }: Props) {
  const [said, setSaid] = useState<string | null>(null);
  const [asked, setAsked] = useState<Asked | null>(null);
  const fronted = doc.places.some((one) => one.said.state === "fronted");
  if (doc.kind !== "rule" || doc.level !== "global") return null;
  if (doc.copyTo.length === 0 && !doc.clipboard && !fronted) return null;
  const text = unfronted(body).trim();
  const toClipboard = (done: Parameters<typeof t>[0]) =>
    void copied(text)
      .then(() => setSaid(t(done)))
      .catch(failed);
  const preview = (to: string) => {
    setSaid(null);
    void ruleCopyPlan(file, to)
      .then((plan) => setAsked({ to, plan }))
      .catch(failed);
  };
  const add = ({ to, plan }: Asked) =>
    void ruleCopy(file, to, plan.adds)
      .then(() => {
        setAsked(null);
        setSaid(fill("agentCopiedToRule", named(to)));
      })
      .catch((e: unknown) => {
        setAsked(null);
        failed(e);
      });
  return (
    <div className="mt-3 text-[12.5px]">
      <div className="flex flex-wrap gap-2">
        {doc.copyTo.map((id) => (
          <Action
            key={id}
            glyph="copy"
            label={fill("agentCopyToRule", named(id))}
            onClick={() => preview(id)}
          />
        ))}
        {doc.clipboard && (
          <Action
            glyph="copy"
            label={t("agentCopyForCursor")}
            onClick={() => toClipboard("agentCopiedForCursor")}
          />
        )}
        {fronted && (
          <Action
            glyph="copy"
            label={t("agentCopyText")}
            onClick={() => toClipboard("agentCopiedText")}
          />
        )}
      </div>
      {asked && (
        <CopyPreview asked={asked} onAdd={() => add(asked)} onCancel={() => setAsked(null)} />
      )}
      {said && (
        <p role="status" className="mt-1.5 text-soft">
          {said}
        </p>
      )}
    </div>
  );
}
