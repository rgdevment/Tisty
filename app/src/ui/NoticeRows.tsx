import { type ReactNode, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { perCount, t } from "../locales";
import { EXIT_SAID, type Exit } from "../skipped";
import Glyph from "./Glyph";
import Menu from "./Menu";
import type { Anchor } from "./menuKeys";

export const quietly =
  "shrink-0 rounded-md text-[11.5px] whitespace-nowrap text-faint hover:text-ink";

export function NoticeList({ children }: { children: ReactNode }) {
  return (
    <ul data-group="" className="mt-2.5 overflow-hidden">
      {children}
    </ul>
  );
}

// The whole row opens the page, and its way out is a button of its own beside it, never inside it.
export function NoticeRow({
  name,
  label,
  act,
  onOpen,
  exit,
  children,
}: {
  name: string;
  label: string;
  act: string;
  onOpen: () => void;
  exit?: ReactNode;
  children: ReactNode;
}) {
  return (
    <li
      data-overview={name}
      className="relative flex items-center gap-3 border-t border-hair px-3 py-2 first:rounded-t-[10px] first:border-t-0 last:rounded-b-[10px] hover:bg-hover"
    >
      <button
        type="button"
        aria-label={label}
        onClick={onOpen}
        className="ringed-inside absolute inset-0 rounded-[inherit]"
      />
      <span aria-hidden="true" className="flex min-w-0 flex-1 items-center gap-2.5">
        {children}
      </span>
      {exit && <span className="relative flex shrink-0">{exit}</span>}
      <span aria-hidden="true" className="shrink-0 text-[11.5px] whitespace-nowrap text-accent">
        {act} ›
      </span>
    </li>
  );
}

export function Exits({
  exits,
  said,
  onExit,
}: {
  exits: Exit[];
  said: string;
  onExit: (how: Exit, from: HTMLElement) => void;
}) {
  const button = useRef<HTMLButtonElement>(null);
  const [at, setAt] = useState<Anchor | null>(null);
  const [only] = exits;
  const several = exits.length > 1;
  const label = t(several ? "skipIt" : EXIT_SAID[only]);
  const leave = (how: Exit) => button.current && onExit(how, button.current);
  const open = () => {
    const box = button.current?.getBoundingClientRect();
    if (box) setAt((was) => (was ? null : { x: box.left, y: box.bottom + 4, top: box.top }));
  };
  return (
    <>
      <button
        ref={button}
        type="button"
        aria-label={`${label} · ${said}`}
        aria-haspopup={several ? "menu" : undefined}
        aria-expanded={several ? at !== null : undefined}
        onClick={() => (several ? open() : leave(only))}
        className={`flex items-center gap-1 ${quietly}`}
      >
        {label}
        {several && <Glyph name="chevron" className="h-[11px] w-[11px]" />}
      </button>
      {at && (
        <Menu
          at={at}
          label={said}
          choices={exits.map((how) => ({
            key: how,
            label: t(EXIT_SAID[how]),
            onPick: () => leave(how),
          }))}
          onClose={() => setAt(null)}
        />
      )}
    </>
  );
}

export function Skipped({
  many,
  rows,
}: {
  many: number;
  rows: { key: string; said: string; back: (from: HTMLElement) => void }[];
}) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <p className="mt-2 ml-1 flex items-center gap-1.5 text-[11.5px] text-faint">
        {perCount("skippedMany", many)}
        <span aria-hidden="true">·</span>
        <button
          type="button"
          data-skipped=""
          aria-expanded={open}
          onClick={() => setOpen(!open)}
          className="rounded-md text-accent hover:underline"
        >
          {t(open ? "skippedHide" : "skippedShow")}
        </button>
      </p>
      {open && (
        <NoticeList>
          {rows.map((one) => (
            <li
              key={one.key}
              className="flex items-center gap-3 border-t border-hair px-3 py-2 first:border-t-0"
            >
              <span className="min-w-0 flex-1 text-[12.5px] text-faint">{one.said}</span>
              <button
                type="button"
                aria-label={`${t("skippedBack")} · ${one.said}`}
                onClick={(e) => one.back(e.currentTarget)}
                className={quietly}
              >
                {t("skippedBack")}
              </button>
            </li>
          ))}
        </NoticeList>
      )}
    </>
  );
}

/** What is pressed goes with its row, so the focus moves on to the next one, or to `back`, the row it brings back, and the change is said. */
export function useLeaving() {
  const top = useRef<HTMLDivElement>(null);
  const [told, setTold] = useState("");
  const leave = (from: HTMLElement, said: string, act: () => void, back?: string) => {
    const row = from.closest("li");
    const rows = [...(row?.parentElement?.children ?? [])];
    const at = row ? rows.indexOf(row) : -1;
    flushSync(() => {
      act();
      setTold(said);
    });
    const near = [...rows.slice(at + 1), ...rows.slice(0, Math.max(at, 0)).reverse()];
    const all = [...(top.current?.querySelectorAll("li") ?? [])];
    const next =
      near.find((one) => one.isConnected) ??
      all.find((one) => back && one.dataset.overview === back) ??
      all[0];
    const to = next?.querySelector("button") ?? top.current?.querySelector("[data-skipped]");
    if (to instanceof HTMLElement) to.focus();
  };
  return { top, told, leave };
}
