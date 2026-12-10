import type { Task } from "../core";
import { fill, t } from "../locales";
import { asksToReopen } from "../owners";
import { clientNamed } from "../who";

const WHY_LINES = 2;

interface Props {
  task: Task;
  onReopen: () => void;
  onLeaveClosed: () => void;
  compact?: boolean;
}

export const reopenWhy = (task: Task): string[] => {
  const asked = task.reopen_asked;
  if (!asked) return [];
  const body = task.log?.find((entry) => entry.id === asked.entry)?.body ?? "";
  return body
    .split("\n")
    .map((line) => line.replace(/^\s*(#{1,6}|[-*+]|\d+[.)]|>)\s+/, "").replace(/[*_`]/g, ""))
    .map((line) => line.trim())
    .filter(Boolean)
    .slice(0, WHY_LINES);
};

export default function ReopenAsk({ task, onReopen, onLeaveClosed, compact }: Props) {
  if (!asksToReopen(task)) return null;
  const named = clientNamed(task.reopen_asked?.via);
  const why = reopenWhy(task);
  const seat =
    "flex shrink-0 items-center gap-1 whitespace-nowrap rounded-md px-1.5 py-px hover:bg-line";
  return (
    <div
      data-reopen-ask=""
      className={
        compact
          ? "mt-1 text-[11.5px]"
          : "mt-3 mb-4 rounded-md border border-hue-amber/40 bg-hue-amber/10 px-2.5 py-2 text-[12.5px]"
      }
    >
      <p className="font-medium text-hue-amber">
        <span aria-hidden="true">↺ </span>
        {named ? fill("agentNamedAsksReopen", named) : t("agentAsksReopen")}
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
          onKeyDown={(e) => e.stopPropagation()}
          onClick={(e) => {
            e.stopPropagation();
            onReopen();
          }}
          className={`${seat} font-medium text-accent`}
        >
          <span aria-hidden="true">↺</span> {t("reopenIt")}
        </button>
        <button
          type="button"
          tabIndex={compact ? -1 : undefined}
          title={fill("leaveClosedIt", task.title)}
          onKeyDown={(e) => e.stopPropagation()}
          onClick={(e) => {
            e.stopPropagation();
            onLeaveClosed();
          }}
          className={`${seat} text-soft hover:text-ink`}
        >
          <span aria-hidden="true">▣</span> {t("leaveClosed")}
        </button>
      </div>
    </div>
  );
}
