import { useAsked } from "../asked";
import { openLink, type Task, taskLeft } from "../core";
import {
  type AheadWhy,
  isBranch,
  type Layers,
  openStage,
  orderedSteps,
  ranked,
  recordsOf,
  stepNumber,
} from "../layered";
import { fill, perCount, t } from "../locales";
import { agentNamed } from "../who";
import { ImportantMark, RecordRow, StageGlyph } from "./LayerBits";
import { countsOf, holdsAPage, type Layer, layerOf } from "./LayerPages";
import { named } from "./Left";
import { stepStageWord } from "./layerWords";
import Section from "./Section";
import Written from "./Written";

interface Props {
  task: Task;
  layers?: Layers;
  onGo: (layer: Layer) => void;
}

const markedBy = (by: string): string => {
  const agent = agentNamed(by);
  return agent ? fill("layerMarkedBy", agent) : t("layerMarkedByYou");
};

function StepLink({
  task,
  step,
  onGo,
}: {
  task: Task;
  step?: string;
  onGo: (layer: Layer) => void;
}) {
  const number = stepNumber(task, step);
  if (!step || number === null) return null;
  return (
    <button
      type="button"
      onClick={() => onGo({ at: "step", step })}
      className="text-accent hover:underline"
    >
      {fill("layerStepN", String(number))}
    </button>
  );
}

const stepLinkOf = (task: Task, step: string | undefined, onGo: (layer: Layer) => void) =>
  stepNumber(task, step) === null ? undefined : <StepLink task={task} step={step} onGo={onGo} />;

export interface Ahead {
  step?: string;
  part?: string;
  text: string;
  why: AheadWhy;
  markedBy?: string;
}

/// Drawn in the order the core worked out; a step or part it names that this task no longer holds is left out.
export const aheadOf = (task: Task, layers?: Layers): Ahead[] =>
  (layers?.upNext ?? []).flatMap(({ step, part, why }): Ahead[] => {
    if (part) {
      const held = layers?.parts?.find((one) => one.id === part);
      return held ? [{ part, text: held.title, why }] : [];
    }
    const found = task.steps?.find((one) => one.id === step);
    return found && step ? [{ step, text: found.text, why, markedBy: task.marks?.[step]?.by }] : [];
  });

const WHY = {
  failedPr: "layerWhyFailedPr",
  openIssue: "layerWhyOpenIssue",
  important: "layerImportant",
  doing: "layerStageDoing",
  todo: "layerStageTodo",
  sayDone: "layerWhySayDone",
} as const satisfies Record<AheadWhy, string>;

const RAISED = new Set<AheadWhy>(["failedPr", "openIssue", "important"]);

const whyOf = (one: Ahead): string =>
  one.why === "important" && one.markedBy ? markedBy(one.markedBy) : t(WHY[one.why]);

export function UpNext({
  task,
  items,
  onGo,
  onPart,
}: Props & { items: readonly Ahead[]; onPart?: (id: string) => void }) {
  if (task.status !== "open" || items.length === 0) return null;
  return (
    <>
      <Section label={t("layerUpNext")} note={t("layerUpNextNote")} />
      <ol className="flex flex-col text-[13px]">
        {items.map((one, index) => (
          <li key={one.step ?? one.part} className="grid grid-cols-[22px_minmax(0,1fr)] py-1">
            <span className="text-[11.5px] leading-[1.9] tabular-nums text-faint">{index + 1}</span>
            <span className="flex flex-wrap items-baseline gap-x-1.5">
              {RAISED.has(one.why) && <ImportantMark whole />}
              {one.part ? (
                <button
                  type="button"
                  onClick={() => one.part && onPart?.(one.part)}
                  className="text-accent hover:underline"
                >
                  {fill("layerPrsOfPart", one.text)}
                </button>
              ) : (
                <>
                  <StepLink task={task} step={one.step} onGo={onGo} />
                  <span className="text-faint">·</span>
                  <span>{one.text}</span>
                </>
              )}
              <span
                className={`text-[11.5px] ${one.why === "failedPr" ? "text-hue-red" : "text-faint"}`}
              >
                · {whyOf(one)}
              </span>
            </span>
          </li>
        ))}
      </ol>
    </>
  );
}

export function StepStages({ task, layers, onGo }: Props) {
  const steps = orderedSteps(task);
  if (steps.length === 0) return null;
  const discarded = task.volume?.steps_discarded ?? 0;
  const note = discarded > 0 ? perCount("layerDiscardedApart", discarded) : undefined;
  return (
    <>
      <Section label={t("layerSteps")} note={note} />
      <ul className="flex flex-col text-[13px]">
        {steps.map((step) => {
          const layer = layerOf(layers, step.id);
          const stage = layer?.stage ?? (step.done ? "done" : "todo");
          const off = stage === "discarded";
          const reachable = holdsAPage(task, layer);
          const counts = countsOf(layer);
          return (
            <li
              key={step.id}
              className="grid grid-cols-[18px_minmax(0,1fr)_auto] items-baseline gap-x-[9px] gap-y-0.5 border-t border-hair py-1.5 first:border-t-0"
            >
              <StageGlyph stage={stage} />
              {reachable ? (
                <button
                  type="button"
                  onClick={() => onGo({ at: "step", step: step.id })}
                  className={`text-left hover:text-accent ${off ? "text-soft line-through decoration-soft/60" : "text-ink"}`}
                >
                  {step.text}
                </button>
              ) : (
                <span className={off ? "text-soft line-through" : undefined}>{step.text}</span>
              )}
              <span className="flex items-baseline gap-1.5">
                {task.marks?.[step.id] && <ImportantMark />}
                {reachable && (
                  <span aria-hidden="true" className="text-[12.5px] text-faint">
                    ›
                  </span>
                )}
              </span>
              <span className="col-start-2 text-[11.5px] text-faint">
                {[
                  stepStageWord(stage),
                  counts,
                  !reachable && stage === "todo" ? t("layerNoPageYet") : "",
                ]
                  .filter(Boolean)
                  .join(" · ")}
                {step.dropped && (
                  <>
                    {": "}
                    <span className="italic">{step.dropped.why}</span>
                  </>
                )}
              </span>
            </li>
          );
        })}
      </ul>
    </>
  );
}

export function PrSection({
  task,
  layers,
  onGo,
  onPart,
  partsOnly,
}: Props & { onPart?: (id: string) => void; partsOnly?: boolean }) {
  const onParts = new Set(layers?.onParts ?? []);
  const prs = partsOnly ? [] : recordsOf(task, "pr").filter((one) => !onParts.has(one.id));
  const parts = (layers?.parts ?? []).filter((part) => part.prs.length > 0);
  const linked = layers?.linked ?? [];
  if (prs.length === 0 && parts.length === 0 && linked.length === 0) return null;
  const all = [...prs, ...parts.flatMap((part) => part.prs)];
  // An open branch with no pull request yet is said apart, as the MCP does, never counted as one.
  const published = all.filter((one) => !isBranch(one));
  const branches = all.filter((one) => isBranch(one) && openStage(one.stage)).length;
  const open = published.filter((one) => openStage(one.stage)).length;
  const said = [
    published.length > 0 ? perCount("layerOpenOf", open, { other: String(published.length) }) : "",
    branches > 0 ? perCount("leftOpenBranches", branches) : "",
  ]
    .filter(Boolean)
    .join(" · ");
  // Only branches that have ended: nothing is open of what it holds.
  const note =
    all.length > 0
      ? said || perCount("layerOpenOf", 0, { other: String(all.length) })
      : perCount("layerLinkedOnly", linked.length);
  return (
    <>
      <Section label={t("layerPrs")} note={note} />
      <ul className="flex flex-col text-[13px]">
        {prs.map((record) => (
          <RecordRow
            key={record.id}
            record={record}
            important={Boolean(task.marks?.[record.id])}
            step={stepLinkOf(task, record.step, onGo)}
            onOpen={() => onGo({ at: "pr", record: record.id })}
          />
        ))}
      </ul>
      {linked.length > 0 && (
        <div className={all.length > 0 ? "mt-2" : undefined}>
          {all.length > 0 && (
            <p className="text-[12.5px] font-semibold text-soft">{t("layerLinkedPrs")}</p>
          )}
          <ul className="flex flex-col text-[13px]">
            {linked.map((one) => (
              <li
                key={one.url}
                className="flex flex-wrap items-baseline gap-x-2 border-t border-hair py-[7px] first:border-t-0"
              >
                <button
                  type="button"
                  onClick={() => void openLink(one.url).catch(() => undefined)}
                  className="tabular-nums text-accent hover:underline"
                >
                  #{one.number}
                </button>
                <span className="min-w-0 flex-[1_1_220px] text-soft">{one.repo}</span>
                <span className="text-[11.5px] text-faint">{t("layerLinkedNoStage")}</span>
              </li>
            ))}
          </ul>
        </div>
      )}
      {parts.map((part) => (
        <div key={part.id} className="mt-2">
          <button
            type="button"
            onClick={() => onPart?.(part.id)}
            className="text-[12.5px] font-semibold text-soft hover:text-accent"
          >
            {fill("layerPrsOfPart", part.title)}
          </button>
          <ul className="flex flex-col text-[13px]">
            {ranked(part.prs).map((record) => (
              <RecordRow key={record.id} record={record} onOpen={() => onPart?.(part.id)} />
            ))}
          </ul>
        </div>
      ))}
    </>
  );
}

interface FinishedProps extends Props {
  onDoc?: (id: string) => void;
  onError?: (problem: unknown) => void;
}

export function Finished({ task, layers, onGo, onDoc, onError }: FinishedProps) {
  const asked = useAsked(() => taskLeft(task.id), [task.id], onError, true);
  const left = Array.isArray(asked) ? asked : [];
  const finished = layers?.finished;
  const said = finished?.word;
  const wasDropped = finished?.dropped ?? task.status === "dropped";
  const summary = said?.trim() ? said : wasDropped ? undefined : layers?.closedWith;
  const unticked = orderedSteps(task).filter((one) => finished?.unticked.includes(one.id));
  const leftOpen = [
    finished?.openPrs ? perCount("layerLeftOpenPrs", finished.openPrs) : "",
    finished?.openBranches ? perCount("layerLeftOpenBranches", finished.openBranches) : "",
    finished?.openIssues ? perCount("layerLeftOpenIssues", finished.openIssues) : "",
  ].filter(Boolean);
  const onParts = new Set(layers?.onParts ?? []);
  const prs = recordsOf(task, "pr").filter((one) => !onParts.has(one.id));
  const kept = prs.filter((one) => one.stage !== "discarded");
  const setAside = prs.length - kept.length;
  const issues = recordsOf(task, "issue");
  const solved = issues.filter((one) => one.stage === "solved");
  const unsolved = issues.filter((one) => openStage(one.stage));
  const dropped = orderedSteps(task).filter((one) => one.dropped);
  const docs = left.filter((one) => one.kind === "doc" && !one.gone);
  const issueRows = (all: typeof issues) =>
    all.map((record) => (
      <RecordRow key={record.id} record={record} why step={stepLinkOf(task, record.step, onGo)} />
    ));

  return (
    <>
      <Section label={t(wasDropped ? "layerDropped" : "layerFinished")} />
      {summary?.trim() ? (
        <div className="flex gap-1.5 text-[13px]">
          <b className="shrink-0 font-semibold">
            {t(wasDropped ? "layerDroppedWhy" : "layerDelivered")}
          </b>
          <Written
            label={t(wasDropped ? "layerDroppedWhy" : "layerDelivered")}
            text={summary}
            onDoc={onDoc}
            className="prose min-w-0 text-[13px]"
          />
        </div>
      ) : (
        wasDropped && <p className="text-[13px] text-faint italic">{t("layerDroppedNoWhy")}</p>
      )}
      {leftOpen.length > 0 && (
        <p role="note" className="mt-1.5 text-[12.5px] text-hue-orange">
          {fill("layerLeftOpen", leftOpen.join(", "))}
        </p>
      )}
      {kept.length > 0 && (
        <ul className="mt-1 flex flex-col text-[13px]">
          {kept.map((record) => (
            <RecordRow
              key={record.id}
              record={record}
              onOpen={() => onGo({ at: "pr", record: record.id })}
            />
          ))}
        </ul>
      )}
      {setAside > 0 && (
        <p className="my-1.5 text-[11.5px] text-faint">{perCount("layerPrsSetAside", setAside)}</p>
      )}
      {solved.length > 0 && (
        <>
          <p className="mt-3 text-[12.5px] font-semibold">{t("layerIssuesSolved")}</p>
          <ul className="flex flex-col text-[13px]">{issueRows(solved)}</ul>
        </>
      )}
      {unsolved.length > 0 && (
        <>
          <p className="mt-3 text-[12.5px] font-semibold">{t("layerIssuesOpen")}</p>
          <ul className="flex flex-col text-[13px]">{issueRows(unsolved)}</ul>
        </>
      )}
      {dropped.length > 0 && (
        <>
          <p className="mt-3 text-[12.5px] font-semibold">{t("layerStepsDiscarded")}</p>
          <ul className="flex flex-col text-[13px]">
            {dropped.map((step) => (
              <li key={step.id} className="grid grid-cols-[18px_minmax(0,1fr)] gap-x-[9px] py-1">
                <StageGlyph stage="discarded" />
                <span>
                  <span className="text-soft line-through">{step.text}</span>
                  {": "}
                  <span className="italic text-faint">{step.dropped?.why}</span>
                </span>
              </li>
            ))}
          </ul>
        </>
      )}
      {unticked.length > 0 && (
        <>
          <p className="mt-3 text-[12.5px] font-semibold">{t("layerStepsUnticked")}</p>
          <ul className="flex flex-col text-[13px]">
            {unticked.map((step) => (
              <li key={step.id} className="grid grid-cols-[18px_minmax(0,1fr)] gap-x-[9px] py-1">
                <StageGlyph stage="todo" />
                <span className="text-soft">{step.text}</span>
              </li>
            ))}
          </ul>
        </>
      )}
      {docs.length > 0 && (
        <p className="mt-3 flex flex-wrap items-baseline gap-x-2 text-[12.5px]">
          <b className="font-semibold">{t("layerToLiving")}</b>
          {docs.map((one) => (
            <button
              key={one.target}
              type="button"
              onClick={() => onDoc?.(one.target.replace("tisty:doc/", ""))}
              className="text-accent hover:underline"
            >
              {named(one)}
            </button>
          ))}
        </p>
      )}
    </>
  );
}
