import type { Task } from "../core";
import { fill, t } from "../locales";
import { asksToTake, noteLines } from "../owners";
import { clientNamed } from "../who";

const WHY_LINES = 2;

interface Props {
  task: Task;
  onGive: () => void;
  onKeep: () => void;
  compact?: boolean;
}

export const takeWhy = (task: Task): string[] =>
  noteLines(task, task.owner_asked?.entry, WHY_LINES);

/** An agent asks to take a task of the person's; it stays theirs until they answer here. */
export default function OwnerAsk({ task, onGive, onKeep, compact }: Props) {
  if (!asksToTake(task)) return null;
  const named = clientNamed(task.owner_asked?.via);
  const why = takeWhy(task);
  const seat =
    "flex shrink-0 items-center gap-1 whitespace-nowrap rounded-md px-1.5 py-px hover:bg-line";
  return (
    <div
      data-owner-ask=""
      className={
        compact
          ? "mt-1 text-[11.5px]"
          : "mt-3 mb-4 rounded-md border border-hue-amber/40 bg-hue-amber/10 px-2.5 py-2 text-[12.5px]"
      }
    >
      <p className="font-medium text-hue-amber">
        <span aria-hidden="true">⇄ </span>
        {named ? fill("agentNamedAsksToTake", named) : t("agentAsksToTake")}
      </p>
      {why.length > 0 && (
        <div className="mt-1 border-l-2 border-hue-amber/40 pl-2 text-soft">
          {why.map((line, at) => (
            <p key={`${at}:${line}`} className={compact ? "truncate" : undefined}>
              {line}
            </p>
          ))}
        </div>
      )}
      <div className="mt-1 flex flex-wrap items-center gap-x-1.5 gap-y-1">
        <button
          type="button"
          tabIndex={compact ? -1 : undefined}
          title={fill("letItDoIt", task.title)}
          onKeyDown={(e) => e.stopPropagation()}
          onClick={(e) => {
            e.stopPropagation();
            onGive();
          }}
          className={`${seat} font-medium text-accent`}
        >
          <span aria-hidden="true">◆</span> {t("letItDo")}
        </button>
        <button
          type="button"
          tabIndex={compact ? -1 : undefined}
          title={fill("stillMineIt", task.title)}
          onKeyDown={(e) => e.stopPropagation()}
          onClick={(e) => {
            e.stopPropagation();
            onKeep();
          }}
          className={`${seat} text-soft hover:text-ink`}
        >
          <span aria-hidden="true">●</span> {t("stillMine")}
        </button>
      </div>
    </div>
  );
}
