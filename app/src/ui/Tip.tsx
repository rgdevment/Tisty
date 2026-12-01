import { useEffect, useId, useRef, useState } from "react";
import { copied } from "../core";
import { t } from "../locales";
import type { Going, Part, Shown } from "../tipping";

interface Props {
  apart: string;
  tip: Shown;
  onOk: () => void;
  onNever: () => void;
  onOff: () => void;
  onGo: (to: Going) => void;
  onShown: () => void;
  onError: (problem: unknown) => void;
}

const SKILL =
  "rounded-md bg-hue-purple/10 px-1 font-mono text-[11.5px] font-semibold text-hue-purple";

export default function Tip({ apart, tip, onOk, onNever, onOff, onGo, onShown, onError }: Props) {
  const [open, setOpen] = useState(false);
  const [took, setTook] = useState(false);
  const steps = useId();
  const card = useRef<HTMLElement>(null);
  const showing = useRef(onShown);

  useEffect(() => {
    showing.current();
  }, []);

  useEffect(() => {
    const away = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      if (!(event.target instanceof Node && card.current?.contains(event.target))) return;
      event.stopPropagation();
      onOk();
    };
    window.addEventListener("keydown", away, true);
    return () => window.removeEventListener("keydown", away, true);
  }, [onOk]);

  const copy = (line: string) =>
    copied(line)
      .then(() => setTook(true))
      .catch(onError);

  return (
    <section
      ref={card}
      role="status"
      aria-label={t("tipsLabel")}
      className={`arrive absolute bottom-3 z-30 w-[340px] rounded-[10px] border border-line bg-bg px-3.5 pt-2.5 pb-3 shadow-lift ${apart}`}
    >
      <div className="flex items-center gap-2 text-[11.5px] text-faint">
        <Mark id={tip.id} />
        <span className="flex-1">{t("tipsLabel")}</span>
        <button
          type="button"
          aria-label={t("tipsOk")}
          title={t("tipsOk")}
          onClick={onOk}
          className="-mr-1 shrink-0 cursor-pointer rounded-md px-1 text-[11.5px] text-faint outline-none hover:text-ink focus-visible:ring-2 focus-visible:ring-accent"
        >
          ✕
        </button>
      </div>
      <b className="mt-1.5 block text-[13px] leading-snug font-semibold">
        <Parts parts={tip.title} />
      </b>
      <p className="mt-1 text-[12.5px] leading-relaxed text-soft">{tip.body}</p>

      {tip.example && (
        <>
          <div className="mt-2.5 flex items-center gap-2 rounded-[10px] border border-line bg-hover py-1.5 pr-1.5 pl-2.5">
            <span className="min-w-0 flex-1">
              <span className="block text-[10.5px] text-faint">{tip.example.label}</span>
              <span className="text-[12.5px] text-ink">
                {tip.example.command && <span className={SKILL}>{tip.example.command}</span>}
                {tip.example.command && " "}
                {tip.example.say}
              </span>
            </span>
            {tip.example.command && (
              <button
                type="button"
                onClick={() => copy(tip.example?.line ?? "")}
                className="shrink-0 cursor-pointer rounded-md border border-line bg-bg px-2 py-0.5 text-[11.5px] text-soft outline-none hover:text-ink focus-visible:ring-2 focus-visible:ring-accent"
              >
                {t(took ? "tipsCopied" : "tipsCopy")}
              </button>
            )}
          </div>
          {tip.example.hint && (
            <p className="mt-1 text-[11.5px] leading-snug text-faint">
              <Parts parts={tip.example.hint} />
            </p>
          )}
        </>
      )}

      {tip.how.length > 0 && (
        <div className="mt-2.5 text-[12.5px] text-soft">
          <button
            type="button"
            aria-expanded={open}
            aria-controls={steps}
            onClick={() => setOpen((was) => !was)}
            className="flex cursor-pointer items-center gap-1.5 rounded-md font-semibold text-ink outline-none focus-visible:ring-2 focus-visible:ring-accent"
          >
            <span
              aria-hidden="true"
              className={`inline-block transition-transform ${open ? "rotate-90" : ""}`}
            >
              ›
            </span>
            {t("tipsHow")}
          </button>
          {open && (
            <ol id={steps} className="mt-1.5 list-decimal space-y-0.5 pl-5 leading-relaxed">
              {tip.how.map((step) => (
                <li key={keyOf(step)}>
                  <Parts parts={step} />
                </li>
              ))}
            </ol>
          )}
        </div>
      )}

      <p className="mt-2.5 text-[11.5px] leading-snug text-faint">{tip.why}</p>

      <div className="mt-3 flex items-center gap-2">
        <button
          type="button"
          onClick={onOk}
          className="cursor-pointer rounded-[10px] bg-accent px-4 py-1.5 text-[12.5px] font-semibold text-bg outline-none focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-offset-2 focus-visible:ring-offset-bg"
        >
          {t("tipsOk")}
        </button>
        <button
          type="button"
          onClick={onNever}
          className="cursor-pointer rounded-[10px] border border-line px-2.5 py-1 text-[12.5px] text-soft outline-none hover:bg-hover focus-visible:ring-2 focus-visible:ring-accent"
        >
          {t("tipsNever")}
        </button>
        {tip.go && (
          <button
            type="button"
            onClick={() => tip.go && onGo(tip.go.to)}
            className="ml-auto cursor-pointer rounded-md px-1 text-[12.5px] text-accent outline-none hover:underline focus-visible:ring-2 focus-visible:ring-accent"
          >
            {tip.go.label}
          </button>
        )}
      </div>
      <div className="mt-2.5 flex items-center gap-2 border-t border-hair pt-2 text-[11.5px] text-faint">
        <span className="flex-1">{t("tipsLocal")}</span>
        <button
          type="button"
          onClick={onOff}
          className="cursor-pointer rounded-md whitespace-nowrap underline underline-offset-2 outline-none hover:text-ink focus-visible:ring-2 focus-visible:ring-accent"
        >
          {t("tipsOff")}
        </button>
      </div>
    </section>
  );
}

const keyOf = (parts: Part[]): string =>
  parts
    .map((part) =>
      "text" in part
        ? `t:${part.text}`
        : "code" in part
          ? `c:${part.code}`
          : `k:${part.keys.join("+")}`,
    )
    .join("|");

function Parts({ parts }: { parts: Part[] }) {
  return (
    <>
      {parts.map((part) =>
        "text" in part ? (
          <span key={keyOf([part])}>{part.text}</span>
        ) : "code" in part ? (
          <span key={keyOf([part])} className={SKILL}>
            {part.code}
          </span>
        ) : (
          <span key={keyOf([part])} className="inline-flex gap-0.5 align-baseline">
            {part.keys.map((key) => (
              <kbd
                key={key}
                className="rounded-md border border-b-2 border-line bg-panel px-1 font-sans text-[11.5px] font-semibold text-ink"
              >
                {key}
              </kbd>
            ))}
          </span>
        ),
      )}
    </>
  );
}

const PATHS: Record<string, string> = {
  skill:
    "m21.64 3.64-1.28-1.28a1.21 1.21 0 0 0-1.72 0L2.36 18.64a1.21 1.21 0 0 0 0 1.72l1.28 1.28a1.2 1.2 0 0 0 1.72 0L21.64 5.36a1.2 1.2 0 0 0 0-1.72ZM14 7l3 3M5 6v4M19 14v4M10 2v2M7 8H3M21 16h-4M11 3H9",
  keys: "M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2ZM6 8h.01M10 8h.01M14 8h.01M18 8h.01M8 12h.01M12 12h.01M16 12h.01M7 16h10",
  earlier: "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8M3 3v5h5M12 7v5l4 2",
  brainsty:
    "M5 6a2 2 0 1 0 0-.01M19 6a2 2 0 1 0 0-.01M12 19a2 2 0 1 0 0-.01M7 6h10M6 8l5 9M18 8l-5 9",
  natural: "M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z",
};

const HUES: Record<string, string> = {
  skill: "text-hue-purple",
  keys: "text-hue-blue",
  earlier: "text-hue-teal",
  brainsty: "text-hue-pink",
  natural: "text-hue-amber",
};

const kindOf = (id: string): string =>
  id.startsWith("skill-") ? "skill" : id === "quick-capture" || id === "palette" ? "keys" : id;

function Mark({ id }: { id: string }) {
  const kind = kindOf(id);
  return (
    <svg
      viewBox="0 0 24 24"
      aria-hidden="true"
      className={`size-[14px] shrink-0 ${HUES[kind] ?? "text-faint"}`}
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d={PATHS[kind] ?? PATHS.natural} />
    </svg>
  );
}
