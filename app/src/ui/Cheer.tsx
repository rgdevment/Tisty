import { useEffect, useRef } from "react";
import type { Task } from "../core";
import { fill, t } from "../locales";

interface Props {
  readonly task: Task;
  readonly onUndo: () => void;
  readonly onDismiss: () => void;
}

const LINGERS = 5000;

export default function Cheer({ task, onUndo, onDismiss }: Props) {
  const dropped = task.status === "dropped";
  const leave = useRef(onDismiss);
  leave.current = onDismiss;
  useEffect(() => {
    const timer = setTimeout(() => leave.current(), LINGERS);
    return () => clearTimeout(timer);
  }, []);

  return (
    <div className="cheer">
      <output className="flex items-center gap-3 rounded-[10px] border border-line bg-bg p-[12px_14px] shadow-lift">
        <span
          aria-hidden="true"
          className={`grid size-[30px] flex-none place-items-center rounded-full text-[13px] ${
            dropped ? "bg-hover text-soft" : "bg-pen-green text-hue-green"
          }`}
        >
          {dropped ? "⊘" : "✓"}
        </span>
        <span className="min-w-0 flex-1">
          <span className="block text-[13px] font-semibold">
            {dropped ? t(task.repeat ? "cheerEnded" : "cheerDropped") : t("done")}
          </span>
          <span title={task.title} className="block truncate text-[11.5px] text-faint">
            {fill("cheerKept", task.title)}
          </span>
        </span>
        <button
          type="button"
          aria-label={fill("cheerUndoWhich", task.title)}
          title={fill("cheerUndoWhich", task.title)}
          onClick={onUndo}
          className="rounded-md px-2 py-1 text-[12.5px] text-accent hover:bg-hover"
        >
          {t("cheerUndo")}
        </button>
      </output>
    </div>
  );
}
