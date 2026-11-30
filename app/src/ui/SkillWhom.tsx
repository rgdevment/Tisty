import { useEffect, useId, useState } from "react";
import { t, type Word } from "../locales";
import { type PlanRow, skillPlan, WHOM, type Whom } from "../skillMaking";

const CHOICES: Record<Whom, { label: Word; said: Word }> = {
  global: { label: "agentForAll", said: "skillWhomAllSaid" },
  claude: { label: "skillWhomClaude", said: "skillWhomClaudeSaid" },
  codex: { label: "skillWhomShared", said: "skillWhomSharedSaid" },
};

const SIGN_TONE = { "+": "text-hue-green", "=": "text-soft", "-": "text-hue-amber" } as const;

interface Props {
  name: string;
  from: string | null;
  whom: Whom;
  onWhom: (whom: Whom) => void;
}

export function usePlan(name: string, from: string | null, whom: Whom): PlanRow[] {
  const [rows, setRows] = useState<PlanRow[]>([]);
  useEffect(() => {
    let live = true;
    skillPlan(name, from, whom)
      .then((found) => live && setRows(found))
      .catch(() => live && setRows([]));
    return () => {
      live = false;
    };
  }, [name, from, whom]);
  return rows;
}

export function PlanRows({ rows }: Readonly<{ rows: readonly PlanRow[] }>) {
  if (rows.length === 0)
    return <p className="mt-1 text-[12.5px] text-soft">{t("skillWrittenNone")}</p>;
  return (
    <ul className="mt-1 flex flex-col gap-1.5">
      {rows.map((one) => (
        <li key={`${one.change}${one.folder}`} className="rounded-md bg-desk px-2.5 py-1.5">
          <div className="flex items-center gap-2">
            <span className={`w-3 font-mono text-[13px] ${SIGN_TONE[one.change]}`}>
              {one.change}
            </span>
            <code className="min-w-0 flex-1 truncate font-mono text-[11.5px]">{one.folder}</code>
          </div>
          <div className="mt-1 flex flex-wrap items-center gap-1 pl-5">
            {one.readers.map((reader) => (
              <span key={reader} className="rounded-md bg-hover px-1.5 py-0.5 text-[11.5px]">
                {reader}
              </span>
            ))}
            <span className="text-[11.5px] text-faint">
              {t(`skillChange${one.change}` as Word)}
            </span>
          </div>
        </li>
      ))}
    </ul>
  );
}

export default function SkillWhom({ name, from, whom, onWhom }: Readonly<Props>) {
  const group = useId();
  return (
    <fieldset className="mt-3">
      <legend className="text-[12.5px] font-medium">{t("agentForWhom")}</legend>
      {WHOM.map((one) => (
        <label
          key={one}
          className={`mt-1.5 flex cursor-pointer gap-2 rounded-md border px-2.5 py-2 text-[13px] ${
            whom === one ? "border-accent bg-accent-soft" : "border-line"
          }`}
        >
          <input
            type="radio"
            name={group}
            checked={whom === one}
            onChange={() => onWhom(one)}
            className="mt-0.5"
          />
          <span className="flex flex-col gap-0.5">
            <span className="font-medium">
              {t(CHOICES[one].label)}
              {one === "global" && (
                <span className="ml-2 text-[11.5px] font-normal text-hue-green">
                  {t("skillRecommended")}
                </span>
              )}
            </span>
            <span className="text-[11.5px] text-soft">{t(CHOICES[one].said)}</span>
          </span>
        </label>
      ))}
      <p className="mt-3 text-[12.5px] font-medium">{t("skillWritten")}</p>
      <PlanRows rows={usePlan(name, from, whom)} />
    </fieldset>
  );
}
