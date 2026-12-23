import { useLayoutEffect, useRef, useState } from "react";
import type { Task } from "../core";
import { t } from "../locales";
import SpreadCard, { type Hand, lit } from "./SpreadCard";
import { TRAY } from "./useDealing";

interface Props {
  waiting: Task[];
  many: number;
  hand: Hand;
  losing: boolean;
  column?: boolean;
}

export default function SpreadTray({ waiting, many, hand, losing, column }: Props) {
  const [whole, setWhole] = useState(false);
  const [spills, setSpills] = useState(false);
  const chips = useRef<HTMLUListElement>(null);

  // biome-ignore lint/correctness/useExhaustiveDependencies: what waits changes what fits
  useLayoutEffect(() => {
    const row = chips.current;
    if (!row || whole) return;
    const weigh = () => setSpills(row.scrollHeight > row.clientHeight);
    weigh();
    if (!window.ResizeObserver) return;
    const watcher = new ResizeObserver(weigh);
    watcher.observe(row);
    return () => watcher.disconnect();
  }, [waiting, whole]);

  const over = hand.over === TRAY && losing;
  const said = losing ? t("spreadOff") : waiting.length ? t("spreadDeal") : t("spreadEmpty");
  const hint = (
    <p className={`min-w-0 text-[12.5px] ${losing ? "text-accent" : "text-faint"}`}>{said}</p>
  );
  const head = (
    <h3 className="flex shrink-0 items-baseline gap-1.5 text-[13px] font-semibold">
      {t("spreadTray")}
      {many > 0 && (
        <span className="text-[11.5px] font-normal text-faint tabular-nums">{many}</span>
      )}
    </h3>
  );
  const skin = `rounded-[10px] transition-colors ${over ? lit(true) : "bg-hover"}`;

  if (column) {
    return (
      <section
        data-tray=""
        aria-label={t("spreadTray")}
        className={`flex max-h-full min-h-0 flex-col gap-2 self-start p-3 ${skin}`}
      >
        {head}
        {waiting.length > 0 && (
          <ul className="scroller -m-0.5 flex min-h-0 flex-col gap-1.5 p-0.5">
            {waiting.map((task) => (
              <li key={task.id}>
                <SpreadCard task={task} hand={hand} look="card" />
              </li>
            ))}
          </ul>
        )}
        {hint}
      </section>
    );
  }

  return (
    <section
      data-tray=""
      aria-label={t("spreadTray")}
      className={`flex shrink-0 items-start gap-3 py-2 pr-2 pl-3 ${skin}`}
    >
      <div className="flex min-h-8 min-w-0 shrink-0 items-center gap-2">
        {head}
        {hint}
      </div>
      {waiting.length > 0 && (
        <ul
          ref={chips}
          className={`-m-0.5 flex min-w-0 flex-1 flex-wrap justify-end gap-2 p-0.5 ${
            whole ? "scroller max-h-44" : "max-h-9 overflow-hidden"
          }`}
        >
          {waiting.map((task) => (
            <li key={task.id} className="min-w-0">
              <SpreadCard task={task} hand={hand} look="chip" />
            </li>
          ))}
        </ul>
      )}
      {(spills || whole) && (
        <button
          type="button"
          aria-expanded={whole}
          onClick={() => setWhole(!whole)}
          className="h-8 shrink-0 rounded-md px-2 text-[11.5px] text-accent hover:bg-hover"
        >
          {t(whole ? "spreadFewer" : "spreadWhole")}
        </button>
      )}
    </section>
  );
}
