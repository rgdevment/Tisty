import { useState } from "react";
import { useAttended } from "../attended";
import { taskRefer } from "../core";
import { t, type Word } from "../locales";
import Papers from "./Papers";
import TaskPick from "./TaskPick";

type Kind = "link" | "doc" | "task";

const KINDS: [Kind, Word][] = [
  ["link", "referLink"],
  ["doc", "referDoc"],
  ["task", "referTask"],
];

export default function RefPick({
  task,
  onAdded,
  onCancel,
  onError,
}: {
  task: string;
  onAdded: () => void;
  onCancel: () => void;
  onError?: (problem: unknown) => void;
}) {
  const [kind, setKind] = useState<Kind>("link");
  const [sending, setSending] = useState(false);

  const refer = (target: string, label?: string) => {
    if (sending) return;
    setSending(true);
    taskRefer(task, target, label)
      .then(onAdded)
      .catch((problem) => onError?.(problem))
      .finally(() => setSending(false));
  };

  return (
    <div
      role="dialog"
      aria-label={t("referAdd")}
      className="mt-2 flex flex-col gap-1.5 rounded-[10px] border border-hair bg-rail p-1.5 text-[13px]"
      onKeyDown={(e) => {
        if (e.key !== "Escape" || e.defaultPrevented) return;
        e.preventDefault();
        e.stopPropagation();
        onCancel();
      }}
    >
      <fieldset aria-label={t("referKinds")} className="flex gap-1 border-0 p-0">
        {KINDS.map(([one, word]) => (
          <button
            key={one}
            type="button"
            aria-pressed={kind === one}
            onClick={() => setKind(one)}
            className={`rounded-md px-2 py-1 text-[11.5px] ${
              kind === one ? "bg-accent-soft text-ink" : "text-faint hover:bg-hover"
            }`}
          >
            {t(word)}
          </button>
        ))}
      </fieldset>
      {kind === "link" && <Web sending={sending} onRefer={refer} onCancel={onCancel} />}
      {kind === "doc" && (
        <Papers
          onPick={(doc) => refer(`tisty:doc/${doc.file}`, doc.title || undefined)}
          onError={onError}
        />
      )}
      {kind === "task" && (
        <TaskPick
          except={task}
          onPick={(one) => refer(`tisty:task/${one.id}`, one.title)}
          onError={onError}
        />
      )}
    </div>
  );
}

function Web({
  sending,
  onRefer,
  onCancel,
}: {
  sending: boolean;
  onRefer: (target: string, label?: string) => void;
  onCancel: () => void;
}) {
  const [address, setAddress] = useState("");
  const [title, setTitle] = useState("");
  const held = useAttended<HTMLInputElement>();
  const ready = /^https?:\/\/\S+$/i.test(address.trim());

  return (
    <form
      className="flex flex-col gap-1.5"
      onSubmit={(e) => {
        e.preventDefault();
        if (ready) onRefer(address.trim(), title.trim() || undefined);
      }}
    >
      <input
        ref={held}
        value={address}
        type="url"
        aria-label={t("referAddressLabel")}
        placeholder={t("referAddress")}
        onChange={(e) => setAddress(e.target.value)}
        className="w-full rounded-md bg-hover px-2.5 py-1.5 outline-none placeholder:text-faint"
      />
      <input
        value={title}
        aria-label={t("referTitle")}
        placeholder={t("referTitle")}
        onChange={(e) => setTitle(e.target.value)}
        className="w-full rounded-md bg-hover px-2.5 py-1.5 outline-none placeholder:text-faint"
      />
      <div className="flex justify-end gap-1.5">
        <button
          type="button"
          onClick={onCancel}
          className="rounded-md px-2.5 py-1 text-[11.5px] text-faint hover:bg-hover"
        >
          {t("referCancel")}
        </button>
        <button
          type="submit"
          disabled={!ready || sending}
          className="rounded-md bg-accent-soft px-2.5 py-1 text-[11.5px] text-ink disabled:opacity-50"
        >
          {t("referSave")}
        </button>
      </div>
    </form>
  );
}
