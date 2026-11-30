import { useState } from "react";
import type { AgentDoc } from "../agentDocs";
import { ASSISTANTS, ruleCopy } from "../agentsSync";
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

const named = (id: string): string => ASSISTANTS.find(([one]) => one === id)?.[1] ?? id;

export default function RuleCopies({ doc, file, body, failed }: Props) {
  const [said, setSaid] = useState<string | null>(null);
  const fronted = doc.places.some((one) => one.said.state === "fronted");
  if (doc.kind !== "rule" || doc.level !== "global") return null;
  if (doc.copyTo.length === 0 && !doc.clipboard && !fronted) return null;
  const text = unfronted(body).trim();
  const toClipboard = (done: Parameters<typeof t>[0]) =>
    void copied(text)
      .then(() => setSaid(t(done)))
      .catch(failed);
  return (
    <div className="mt-3 text-[12.5px]">
      <div className="flex flex-wrap gap-2">
        {doc.copyTo.map((id) => (
          <Action
            key={id}
            glyph="copy"
            label={fill("agentCopyToRule", named(id))}
            onClick={() =>
              void ruleCopy(file, id)
                .then(() => setSaid(fill("agentCopiedToRule", named(id))))
                .catch(failed)
            }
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
      {said && (
        <p role="status" className="mt-1.5 text-soft">
          {said}
        </p>
      )}
    </div>
  );
}
