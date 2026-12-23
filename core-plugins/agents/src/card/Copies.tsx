import { useState } from "react";
import { assistantNamed } from "../assistants";
import { unfronted } from "../front";
import { fill, t, type Word } from "../locales";
import { copyRule, copyText } from "../tisty";
import type { Rights } from "./Card";
import { Action } from "./parts";
import type { Hands, Read } from "./useCard";

export default function Copies({
  id,
  read,
  rights,
  hands,
}: Readonly<{ id: string; read: Read; rights: Rights; hands: Hands }>) {
  const [said, setSaid] = useState<string | null>(null);
  const { doc, body } = read;
  if (doc.kind !== "rule" || doc.level !== "global") return null;
  const to = rights.write ? doc.copyTo : [];
  const fronted = rights.copy && doc.places.some((one) => one.said.state === "fronted");
  const cursor = rights.copy && doc.clipboard;
  if (to.length === 0 && !cursor && !fronted) return null;
  const copy = (done: Word) => {
    copyText(unfronted(body).trim())
      .then(() => setSaid(t(done)))
      .catch(hands.failed);
  };
  const add = (one: string) =>
    void hands
      .ask(() => copyRule(id, one))
      .then((done) => setSaid(done ? fill("agentCopiedToRule", assistantNamed(one)) : null));
  return (
    <div className="mt-3 text-[12.5px]">
      <div className="flex flex-wrap gap-2">
        {to.map((one) => (
          <Action
            key={one}
            glyph="copy"
            label={fill("agentCopyToRule", assistantNamed(one))}
            disabled={hands.busy}
            onClick={() => add(one)}
          />
        ))}
        {cursor && (
          <Action
            glyph="copy"
            label={t("agentCopyForCursor")}
            onClick={() => copy("agentCopiedForCursor")}
          />
        )}
        {fronted && (
          <Action glyph="copy" label={t("agentCopyText")} onClick={() => copy("agentCopiedText")} />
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
