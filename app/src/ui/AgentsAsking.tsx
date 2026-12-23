import { useState } from "react";
import { fill, t } from "../locales";
import type { AgentsAsked } from "../plugins/asking";
import {
  type Asking,
  Changes,
  LeftUndone,
  movedIn,
  openAtOnce,
  Trouble,
  useAnswer,
} from "./AskingParts";
import Modal from "./Modal";
import PathSaid from "./PathSaid";
import { mild, strong } from "./Rows";

const TITLE = {
  applies: "pluginAgentsAppliesTitle",
  leaves: "pluginAgentsLeavesTitle",
  quits: "pluginAgentsQuitsTitle",
  leads: "pluginAgentsLeadsTitle",
  makes: "pluginAgentsMakesTitle",
  copies: "pluginAgentsCopiesTitle",
  starts: "pluginAgentsStartsTitle",
  moves: "pluginAgentsMovesTitle",
} as const;

const MEANS = {
  applies: "pluginAgentsApplies",
  leaves: "pluginAgentsLeaves",
  quits: "pluginAgentsQuits",
  leads: "pluginAgentsLeads",
  makes: "pluginAgentsMakes",
  copies: "pluginAgentsCopies",
  starts: "pluginAgentsStarts",
  moves: "pluginAgentsMoves",
} as const;

const YES = {
  applies: "pluginAgentsAppliesYes",
  leaves: "pluginAgentsLeavesYes",
  quits: "agentSkillLeave",
  leads: "pluginAgentsLeadsYes",
  makes: "pluginAgentsMakesYes",
  copies: "pluginAgentsCopiesYes",
  starts: "pluginAgentsStartsYes",
  moves: "pluginAgentsMovesYes",
} as const;

const LEFT_FOR = [
  ["asks", "pluginAgentsLeftAsks"],
  ["gone", "pluginAgentsLeftGone"],
  ["paused", "pluginAgentsLeftPaused"],
  ["empty", "pluginAgentsLeftEmpty"],
  ["shut", "pluginAgentsLeftShut"],
  ["changed", "pluginAgentsLeftChanged"],
] as const;

const FILE_DOES = {
  makes: "pluginAgentsFileMakes",
  changes: "pluginAgentsFileChanges",
  removes: "pluginAgentsFileRemoves",
} as const;

type OneFile = AgentsAsked["files"][number];

const saysOf = (one: Pick<OneFile, "lines">) => JSON.stringify(one.lines);

// Files that change alike are one change, however many agents read it.
function alike(files: AgentsAsked["files"]): readonly (readonly OneFile[])[] {
  const all = new Map<string, OneFile[]>();
  for (const one of files) {
    const key = JSON.stringify([one.does, one.onlyEndings, one.endings, saysOf(one)]);
    all.set(key, [...(all.get(key) ?? []), one]);
  }
  return [...all.values()];
}

function FileChange({ all, open }: { all: readonly OneFile[]; open: boolean }) {
  const [shown, setShown] = useState(open);
  const [one] = all;
  const does = one.does === "makes" || one.does === "removes" ? one.does : "changes";
  return (
    <li className="px-3 py-2.5">
      {all.map(({ at, assistant }) => (
        <p key={at} className="flex flex-wrap items-baseline justify-between gap-x-4 text-[12.5px]">
          <span className="min-w-0 text-ink">
            <PathSaid at={at} />
          </span>
          <span className="text-[11.5px] text-faint">{fill(FILE_DOES[does], assistant)}</span>
        </p>
      ))}
      <button
        type="button"
        aria-expanded={shown}
        className="mt-1 text-[11.5px] text-soft underline"
        onClick={() => setShown(!shown)}
      >
        {shown ? t("pluginTogetherHide") : fill("pluginTogetherShow", String(movedIn(one)))}
      </button>
      {shown && <Changes asked={one} brief />}
      {shown && one.cut && (
        <p className="mt-2 text-[11.5px] text-faint">{t("pluginAgentsFileCut")}</p>
      )}
    </li>
  );
}

function Named({ why, all, paths }: { why: string; all: readonly string[]; paths?: boolean }) {
  if (all.length === 0) return null;
  return (
    <div className="mt-3 text-[12.5px] leading-relaxed text-soft">
      <p>{why}</p>
      <ul className={paths ? "text-[11.5px] text-faint" : "text-ink"}>
        {all.map((one) => (
          <li key={one}>{paths ? <PathSaid at={one} /> : one}</li>
        ))}
      </ul>
    </div>
  );
}

export default function AgentsAsking({ asked, question }: Asking<AgentsAsked>) {
  const { ready, busy, trouble, left, no, yes } = useAnswer(question);
  const [changes] = useState(() => alike(asked.files));
  const [opened] = useState(() => openAtOnce(changes.map(([one]) => one)));
  if (left) return <LeftUndone places={left} why={t("pluginAgentsLeftWhy")} onClose={no} />;
  const named = asked.title || t("untitledDoc");
  const whom = asked.to ?? t("pluginAgentsAll");
  const compares = asked.rule !== null || asked.files.length > 0;
  return (
    <Modal
      title={fill(TITLE[asked.does], asked.plugin, asked.does === "makes" ? whom : named)}
      wide={compares ? "page" : true}
      uncalled
      onClose={no}
    >
      <p className="text-[13px] leading-relaxed text-soft">
        {fill(MEANS[asked.does], whom)}
        {asked.everywhere && ` ${t("pluginAgentsEverywhere")}`}
        {asked.does === "starts" && !asked.everywhere && ` ${t("skillNewHere")}`}
      </p>
      <div className="max-h-[60vh] overflow-auto">
        <Named why={t("pluginAgentsLoses")} all={asked.loses} />
        {LEFT_FOR.map(([why, word]) => (
          <Named
            key={why}
            paths
            why={t(word)}
            all={asked.untouched.filter((one) => one.why === why).map((one) => one.at)}
          />
        ))}
        <Named paths why={t("pluginAgentsLoose")} all={asked.loose} />
        {asked.rule && <Changes asked={asked.rule} brief />}
        {changes.length > 0 ? (
          <>
            <p className="mt-3 text-[12.5px] text-soft">
              {fill("pluginAgentsFiles", String(asked.files.length))}
            </p>
            <ul className="mt-1.5 divide-y divide-hair rounded-[10px] border border-hair">
              {changes.map((all, n) => (
                <FileChange
                  key={all[0].at}
                  all={all}
                  open={opened.has(n) && (!asked.rule || saysOf(asked.rule) !== saysOf(all[0]))}
                />
              ))}
            </ul>
          </>
        ) : (
          <p className="mt-2.5 text-[12.5px] text-soft">{t("pluginAgentsNoFile")}</p>
        )}
      </div>
      <Trouble said={trouble} />
      <div className="mt-5 flex justify-end gap-2">
        <button type="button" className={mild} disabled={busy} onClick={no}>
          {t("pluginWriteNo")}
        </button>
        <button type="button" className={strong} disabled={!ready} onClick={() => yes([])}>
          {t(YES[asked.does])}
        </button>
      </div>
    </Modal>
  );
}
