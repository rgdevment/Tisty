import { useEffect, useId, useState } from "react";
import type { AgentDoc, SkillFolder as PlanRow, AgentWhom as Whom } from "tisty-api";
import { t, type Word } from "../locales";
import { fileSaid } from "../places";
import { folderOf } from "../skillHead";
import { moveSkill, planOf } from "../tisty";
import { Chips } from "./parts";
import type { Hands } from "./useCard";

const CHOICES: readonly { to: Whom; label: Word; said: Word }[] = [
  { to: "global", label: "agentForAll", said: "skillWhomAllSaid" },
  { to: "claude", label: "skillWhomClaude", said: "skillWhomClaudeSaid" },
  { to: "shared", label: "skillWhomShared", said: "skillWhomSharedSaid" },
];

const SIGN = {
  add: { sign: "+", tone: "text-hue-green", word: "skillChange+" },
  keep: { sign: "=", tone: "text-soft", word: "skillChange=" },
  leave: { sign: "-", tone: "text-hue-amber", word: "skillChange-" },
} as const;

export const whomOf = (level: string): Whom =>
  level === "global" || level === "claude" ? level : "shared";

function Plan({ rows }: Readonly<{ rows: readonly PlanRow[] }>) {
  if (rows.length === 0) return <p className="mt-1 text-soft">{t("skillWrittenNone")}</p>;
  return (
    <ul className="mt-1 flex flex-col gap-1.5">
      {rows.map((one) => (
        <li key={`${one.change}${one.folder}`} className="rounded-md bg-desk px-2.5 py-1.5">
          <div className="flex items-center gap-2">
            <span className={`w-3 font-mono text-[13px] ${SIGN[one.change].tone}`}>
              {SIGN[one.change].sign}
            </span>
            <code
              className="min-w-0 flex-1 truncate font-mono text-[11.5px]"
              title={fileSaid(one.folder)}
            >
              {fileSaid(one.folder)}
            </code>
          </div>
          <div className="mt-1 flex flex-wrap items-center gap-1 pl-5">
            <Chips names={one.readers} />
            <span className="text-[11.5px] text-faint">{t(SIGN[one.change].word)}</span>
          </div>
        </li>
      ))}
    </ul>
  );
}

export default function WhomAsk({
  id,
  doc,
  start,
  hands,
  onClose,
}: Readonly<{ id: string; doc: AgentDoc; start: Whom; hands: Hands; onClose: () => void }>) {
  const from = whomOf(doc.level);
  const [to, setTo] = useState(start);
  const [rows, setRows] = useState<readonly PlanRow[] | null>(null);
  const group = useId();
  const name = folderOf(doc);
  useEffect(() => {
    let live = true;
    planOf(name, to, from)
      .then((found) => live && setRows(found))
      .catch(() => live && setRows(null));
    return () => {
      live = false;
    };
  }, [name, from, to]);
  const save = () =>
    void hands
      .ask(() => moveSkill(id, to))
      .then((done) => {
        if (done) onClose();
      });
  return (
    <div className="my-2 rounded-[10px] border border-line bg-sheet px-3 pt-1 pb-3">
      <fieldset className="m-0 border-0 p-0">
        <legend className="sr-only">{t("agentForWhom")}</legend>
        {CHOICES.map((one) => (
          <label
            key={one.to}
            className={`mt-1.5 flex cursor-pointer gap-2 rounded-md border px-2.5 py-2 text-[13px] ${
              to === one.to ? "border-accent bg-accent-soft" : "border-line"
            }`}
          >
            <input
              type="radio"
              name={group}
              checked={to === one.to}
              onChange={() => setTo(one.to)}
              className="mt-0.5 accent-accent"
            />
            <span className="flex flex-col gap-0.5">
              <span className="font-medium">
                {t(one.label)}
                {one.to === "global" && (
                  <span className="ml-2 text-[11.5px] font-normal text-hue-green">
                    {t("skillRecommended")}
                  </span>
                )}
              </span>
              <span className="text-[11.5px] text-soft">{t(one.said)}</span>
            </span>
          </label>
        ))}
      </fieldset>
      <p className="mt-3 font-medium">{t("skillWritten")}</p>
      {rows && <Plan rows={rows} />}
      <p className="mt-3 text-soft">{t("skillWhomNote")}</p>
      <div className="mt-3 flex justify-end gap-2">
        <button
          type="button"
          onClick={onClose}
          className="rounded-md border border-line px-2.5 py-1 text-soft"
        >
          {t("cancel")}
        </button>
        <button
          type="button"
          disabled={to === from || hands.busy}
          onClick={save}
          className="rounded-md bg-accent px-2.5 py-1 text-bg disabled:bg-hair disabled:text-soft"
        >
          {t("skillSave")}
        </button>
      </div>
    </div>
  );
}
