import { useId, useState } from "react";
import type { PluginCreate } from "tisty-api";
import { nameOf, STARTS } from "tisty-diagrams/read";
import { useAttended } from "../attended";
import { locale, t } from "../locales";
import Modal from "./Modal";

// The name follows the kind until the person types one, so a quick diagram is named for what it is.
export default function DiagramMaking({
  create,
  onMake,
  onClose,
}: Readonly<{
  create?: PluginCreate;
  onMake: (name: string, kind: string) => void;
  onClose: () => void;
}>) {
  const starts =
    create?.starts ?? STARTS.map((id) => ({ id, title: nameOf(id, locale()) as string }));
  const first = starts.find((one) => one.id === "flowchart") ?? starts[0];
  const [kind, setKind] = useState(first.id);
  const [name, setName] = useState(first.title);
  const [typed, setTyped] = useState(false);
  const held = useAttended<HTMLInputElement>();
  const group = useId();

  const called = t(create ? "pluginCreateName" : "diagramName");
  const done = () => {
    const wanted = name.trim();
    if (wanted) onMake(wanted, kind);
  };

  return (
    <Modal title={create?.title ?? t("newDiagram")} onClose={onClose}>
      <input
        ref={held}
        onFocus={(e) => e.target.select()}
        value={name}
        onChange={(e) => {
          setName(e.target.value);
          setTyped(true);
        }}
        onKeyDown={(e) => e.key === "Enter" && done()}
        placeholder={called}
        aria-label={called}
        className="w-full rounded-[10px] bg-hover px-3 py-2 text-[13px] outline-none placeholder:text-faint"
      />
      <fieldset className="mt-2.5 flex flex-col gap-0.5 border-0 p-0">
        <legend className="mb-1 text-[11.5px] tracking-[0.04em] text-faint uppercase">
          {t("diagramKindAsk")}
        </legend>
        {starts.map((one) => (
          <label
            key={one.id}
            className="flex cursor-pointer items-center gap-2 rounded-md px-2 py-1 text-[13px] hover:bg-hover"
          >
            <input
              type="radio"
              name={group}
              checked={kind === one.id}
              onChange={() => {
                setKind(one.id);
                if (!typed) setName(one.title);
              }}
            />
            {one.title}
          </label>
        ))}
      </fieldset>
      <div className="mt-3 flex gap-2">
        <button
          type="button"
          onClick={done}
          className="rounded-[10px] bg-accent px-3 py-1.5 text-[12.5px] text-bg"
        >
          {t("create")}
        </button>
        <button
          type="button"
          onClick={onClose}
          className="rounded-[10px] px-3 py-1.5 text-[12.5px] text-soft hover:bg-hover"
        >
          {t("cancel")}
        </button>
      </div>
    </Modal>
  );
}
