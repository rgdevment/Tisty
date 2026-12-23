import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { begun } from "tisty-editor/read";
import { platform } from "tisty-platform";
import { useAttended } from "../attended";
import { offered, saveToCalendar } from "../calendaring";
import type { Change, List, Task } from "../core";
import { cadence, clockOf, whenLabel } from "../format";
import { t } from "../locales";
import { placed, QUADRANTS, said } from "../quadrants";
import { useMinute } from "../today";
import { useEdge } from "./edge";
import Glyph from "./Glyph";
import { stepped } from "./menuKeys";
import Recall from "./Recall";
import When from "./When";

interface Props {
  task: Task;
  lists: List[];
  known: string[];
  onPatch: (change: Change) => void;
  onError?: (problem: unknown) => void;
}

type Slot = "date" | "deadline" | "priority" | "list" | "tags" | "recall" | "repeat";

export default function Fields({ task, lists, known, onPatch, onError }: Props) {
  const minute = useMinute();
  const [open, setOpen] = useState<Slot | null>(null);
  const cycle = task.repeat;
  const [until, setUntil] = useState(false);
  const list = lists.find((l) => l.id === task.list);
  const offeredLists = lists.filter((one) => !one.archived || one.id === task.list);
  const close = () => setOpen(null);
  const apply = (change: Change) => {
    onPatch(change);
    close();
  };

  return (
    <div className="mb-3 flex flex-wrap items-center gap-1.5">
      <Held
        slot="list"
        open={open}
        onOpen={setOpen}
        tint="bg-mark-list"
        empty={list === undefined}
        label={`@ ${list?.name ?? t("fieldList")}`}
      >
        <Sheet label={t("fieldList")} onClose={close}>
          {offeredLists.length > 0 && (
            <Rows label={t("fieldList")}>
              {list && (
                <Row on={false} onPick={() => apply({ inbox: true })}>
                  {t("noList")}
                </Row>
              )}
              {offeredLists.map((one) => (
                <Row key={one.id} on={one.id === task.list} onPick={() => apply({ list: one.id })}>
                  {one.name}
                </Row>
              ))}
            </Rows>
          )}
          <Filing onName={(name) => apply({ listNamed: name })} />
        </Sheet>
      </Held>

      {(["date", "deadline"] as const).map((slot) => {
        const spec = task[slot];
        return (
          <Held
            key={slot}
            slot={slot}
            open={open}
            onOpen={setOpen}
            tint={slot === "date" ? "bg-mark-date" : "bg-mark-deadline"}
            empty={!spec}
            label={`${slot === "date" ? "☀" : "⚑"} ${spec ? whenLabel(spec, minute) : t(fieldOf(slot))}`}
          >
            <Sheet roomy label={t(fieldOf(slot))} onClose={close}>
              <When
                value={spec?.at.slice(0, 10)}
                clock={spec?.has_time ? spec.at.slice(11, 16) : undefined}
                onPick={(at) => apply(slot === "date" ? { date: at } : { deadline: at })}
                onClear={() => apply(slot === "date" ? { noDate: true } : { noDeadline: true })}
                onClose={close}
              />
            </Sheet>
          </Held>
        );
      })}

      <Held
        slot="priority"
        menu
        open={open}
        onOpen={setOpen}
        tint="bg-mark-priority"
        empty={!placed(task.priority)}
        label={`! ${placed(task.priority) ? said(task.priority) : t("fieldPriority")}`}
      >
        <Sheet menu label={t("fieldPriority")} onClose={close}>
          {[...QUADRANTS, "unset" as const].map((level) => (
            <Row
              key={level}
              on={placed(level) && level === task.priority}
              onPick={() => apply({ priority: level })}
            >
              {said(level)}
            </Row>
          ))}
        </Sheet>
      </Held>

      {until && task.repeat && (
        <Sheet
          roomy
          label={t("endsOn")}
          onClose={() => setUntil(false)}
          onLeave={(to) => {
            setUntil(false);
            if (!to.closest("[role=menu]")) close();
          }}
        >
          <When
            never
            confirm={t("endsOn")}
            value={task.repeat.until ?? undefined}
            onPick={(at) => {
              setUntil(false);
              if (task.repeat) apply({ repeat: { ...task.repeat, until: at.slice(0, 10) } });
            }}
            onClear={() => setUntil(false)}
            onClose={() => setUntil(false)}
          />
        </Sheet>
      )}

      <Held
        slot="repeat"
        menu
        open={open}
        onOpen={setOpen}
        tint="bg-mark-repeat"
        empty={!task.repeat}
        label={`↻ ${task.repeat ? cadence(task.repeat) : t("fieldRepeat")}`}
      >
        <Sheet
          menu
          label={t("fieldRepeat")}
          onClose={close}
          onLeave={() => {
            if (!until) close();
          }}
        >
          {CADENCES.map(({ every, unit }) => (
            <Row
              key={`${every}${unit}`}
              on={cycle?.each.every === every && cycle.each.unit === unit}
              onPick={() =>
                apply({
                  repeat: {
                    from: task.repeat?.from ?? (task.date ? "due" : "done"),
                    each: { every, unit },
                  },
                })
              }
            >
              {cadence({ from: "due", each: { every, unit } })}
            </Row>
          ))}
          {cycle && (
            <>
              <Row onPick={() => setUntil(true)}>{t("endsOn")}</Row>
              {cycle.until && (
                <Row onPick={() => apply({ repeat: { ...cycle, until: null } })}>{t("noEnd")}</Row>
              )}
              <Row onPick={() => apply({ noRepeat: true })}>{t("endRepeat")}</Row>
            </>
          )}
        </Sheet>
      </Held>

      {task.tags?.map((tag) => (
        <Worn
          key={tag}
          tint="bg-mark-tag"
          label={`# ${tag}`}
          onDrop={() => onPatch({ untag: tag })}
        />
      ))}

      <Held
        slot="tags"
        open={open}
        onOpen={setOpen}
        tint="bg-mark-tag"
        empty
        label={`# ${t("fieldTag")}`}
      >
        <Sheet label={t("fieldTag")} onClose={close}>
          <Naming
            known={known}
            taken={task.tags ?? []}
            onName={(name) => apply({ addTag: name })}
          />
        </Sheet>
      </Held>

      {task.reminders?.map((at) => (
        <Worn
          key={at.at}
          tint={task.repeat ? "bg-mark-repeat" : "bg-hover"}
          glyph="bell"
          named={t("reminder")}
          label={
            task.repeat
              ? `↻ ${cadence(task.repeat)}${clockOf(at) ? ` · ${clockOf(at)}` : ""}`
              : whenLabel(at, minute)
          }
          onDrop={() => onPatch({ unremind: civil(at.at) })}
        />
      ))}

      <Held
        slot="recall"
        open={open}
        onOpen={setOpen}
        tint="bg-hover"
        empty
        glyph="bell"
        label={t("reminder")}
      >
        <Sheet roomy label={t("reminder")} onClose={close}>
          <Recall
            on={task.date ?? task.deadline}
            due={!task.date && !!task.deadline}
            taken={(task.reminders ?? []).map((one) => civil(one.at))}
            onAdd={(at) => apply({ remind: at })}
            onClose={close}
          />
        </Sheet>
      </Held>

      {(task.date ?? task.deadline) && <Saving task={task.id} onError={onError} />}
    </div>
  );
}

function Saving({ task, onError }: { task: string; onError?: (problem: unknown) => void }) {
  const [asking, setAsking] = useState(false);
  const fail = (problem: unknown) => onError?.(problem);
  const save = () =>
    saveToCalendar(task)
      .then((saved) => setAsking(!saved))
      .catch(fail);

  return (
    <span className="relative inline-flex">
      <button
        type="button"
        title={t("calendarSaveWhy")}
        onClick={() => {
          void save();
        }}
        className="inline-flex items-center gap-1.5 rounded-md border border-line px-2.5 py-1 text-[11.5px] text-faint hover:bg-hover hover:text-ink"
      >
        <Glyph name="calendar" className="h-[13px] w-[13px]" />
        {t("calendarSave")}
      </button>
      {asking && (
        <Sheet label={t("calendarSave")} onClose={() => setAsking(false)}>
          <p className="px-2.5 pt-1.5 pb-1 text-[11.5px] text-faint">{t("calendarWhich")}</p>
          <Rows label={t("calendarWhich")}>
            {offered(platform.abilities.appleCalendar)
              .filter((one) => !one.away)
              .map((one) => (
                <Row
                  key={one.choice}
                  onPick={() => {
                    setAsking(false);
                    saveToCalendar(task, one.choice).catch(fail);
                  }}
                >
                  {t(one.label)}
                </Row>
              ))}
          </Rows>
          <p className="px-2.5 pt-1 pb-1.5 text-[11.5px] text-faint">{t("calendarWhichLater")}</p>
        </Sheet>
      )}
    </span>
  );
}

interface HeldProps {
  slot: Slot;
  open: Slot | null;
  tint: string;
  empty: boolean;
  glyph?: string;
  label: string;
  menu?: boolean;
  onOpen: (slot: Slot | null) => void;
  children: React.ReactNode;
}

function Held({ slot, open, tint, empty, glyph, label, menu, onOpen, children }: HeldProps) {
  return (
    <span className="relative inline-flex">
      <button
        type="button"
        aria-expanded={open === slot}
        aria-haspopup={menu ? "menu" : "dialog"}
        onClick={() => onOpen(open === slot ? null : slot)}
        className={`inline-flex items-center gap-1.5 rounded-md px-2.5 py-1 text-[11.5px] ${
          empty ? "border border-dashed border-line text-faint" : `${tint} text-ink`
        }`}
      >
        {empty && <span className="text-[13px] leading-none">＋</span>}
        {glyph && <Glyph name={glyph} className="h-[13px] w-[13px]" />}
        {label}
      </button>
      {open === slot && children}
    </span>
  );
}

function Worn({
  label,
  tint,
  glyph,
  named,
  onDrop,
}: {
  label: string;
  tint: string;
  glyph?: string;
  named?: string;
  onDrop: () => void;
}) {
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-md py-1 pr-1 pl-2.5 text-[11.5px] ${tint}`}
    >
      {glyph && <Glyph name={glyph} className="h-[13px] w-[13px]" />}
      {label}
      <button
        type="button"
        aria-label={[t("remove"), named, label].filter(Boolean).join(" ")}
        onClick={onDrop}
        className="flex h-4 w-4 items-center justify-center rounded-md text-faint hover:bg-line hover:text-ink"
      >
        ×
      </button>
    </span>
  );
}

const ROWS = "[role^=menuitem], :scope > button";

const enter = (sheet: HTMLElement) =>
  (
    sheet.querySelector<HTMLElement>("[aria-checked=true]") ??
    sheet.querySelector<HTMLElement>("input, textarea, button")
  )?.focus();

const walk = (event: React.KeyboardEvent<HTMLElement>) => {
  if (event.defaultPrevented || event.nativeEvent.isComposing) return;
  if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
  const sheet = event.currentTarget;
  const rows = [...sheet.querySelectorAll<HTMLElement>(ROWS)];
  if (rows.length === 0) return;
  const on = event.target as HTMLElement;
  let to: HTMLElement | undefined;
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    const stops = [...sheet.querySelectorAll<HTMLElement>(`${ROWS}, input`)];
    to = stops[stepped(stops.length, stops.indexOf(on), event.key === "ArrowDown" ? 1 : -1)];
  } else if (!(on instanceof HTMLInputElement)) {
    if (event.key === "Home") to = rows[0];
    if (event.key === "End") to = rows[rows.length - 1];
  }
  if (!to) return;
  event.preventDefault();
  event.stopPropagation();
  to.focus();
};

function Sheet({
  children,
  label,
  menu,
  roomy,
  onClose,
  onLeave = onClose,
}: {
  children: React.ReactNode;
  label: string;
  menu?: boolean;
  roomy?: boolean;
  onClose: () => void;
  onLeave?: (to: Element) => void;
}) {
  const { box, away } = useEdge<HTMLDivElement>();
  const came = useRef<HTMLElement | null>(null);
  const settling = useRef(0);
  const leave = useRef(onLeave);
  leave.current = onLeave;

  useLayoutEffect(() => {
    came.current = document.activeElement as HTMLElement | null;
  }, []);

  useEffect(() => {
    if (box.current) enter(box.current);
    return () => {
      window.clearTimeout(settling.current);
      if (nowhere()) came.current?.focus?.();
    };
  }, [box]);

  // Only once the focus has landed is it known whether it left, and an iframe never names itself in the event.
  const settle = (event: React.SyntheticEvent) => {
    const from = event.target as HTMLElement;
    window.clearTimeout(settling.current);
    settling.current = window.setTimeout(() => {
      const sheet = box.current;
      const to = document.activeElement;
      if (!sheet || sheet.contains(to)) return;
      if (to && to !== document.body) leave.current(to);
      else if (!from.isConnected) enter(sheet);
    });
  };

  return (
    <>
      <span
        aria-hidden="true"
        className="fixed inset-0 z-10"
        onMouseDown={(event) => event.preventDefault()}
        onClick={onClose}
      />
      <div
        ref={box}
        role={menu ? "menu" : "dialog"}
        aria-label={label}
        tabIndex={-1}
        onBlur={settle}
        onClick={settle}
        onKeyDown={(event) => {
          if (event.key !== "Escape") return walk(event);
          event.preventDefault();
          event.stopPropagation();
          onClose();
        }}
        className={`absolute z-20 rounded-[10px] border border-line bg-bg p-[5px] text-[12.5px] shadow-lift ${
          away.right ? "right-0" : "left-0"
        } ${away.up ? "bottom-7" : "top-7"} ${roomy ? "w-[248px]" : "max-h-64 w-56 overflow-auto"}`}
      >
        {children}
      </div>
    </>
  );
}

const nowhere = () => !document.activeElement || document.activeElement === document.body;

function Rows({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div role="menu" aria-label={label}>
      {children}
    </div>
  );
}

function Row({
  children,
  on,
  onPick,
}: {
  children: React.ReactNode;
  on?: boolean;
  onPick: () => void;
}) {
  return (
    <button
      type="button"
      {...(on === undefined ? { role: "menuitem" } : { role: "menuitemradio", "aria-checked": on })}
      tabIndex={-1}
      onClick={onPick}
      className="block w-full rounded-md px-2.5 py-1.5 text-left text-ink hover:bg-hover"
    >
      {children}
    </button>
  );
}

function Filing({ onName }: { onName: (name: string) => void }) {
  const [text, setText] = useState("");

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        const name = text.trim();
        if (name) onName(name);
      }}
    >
      <input
        value={text}
        placeholder={t("namedList")}
        aria-label={t("namedList")}
        onChange={(e) => setText(e.target.value)}
        className="w-full rounded-md bg-hover px-2.5 py-1.5 outline-none placeholder:text-faint"
      />
    </form>
  );
}

function Naming({
  known,
  taken,
  onName,
}: {
  known: string[];
  taken: string[];
  onName: (name: string) => void;
}) {
  const held = useAttended<HTMLInputElement>();
  const [text, setText] = useState("");
  const typed = text.trim().replace(/^#/, "").toLowerCase();
  const offered = known.filter((one) => !taken.includes(one) && begun(one, typed));

  return (
    <>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          if (typed) onName(typed);
        }}
      >
        <input
          ref={held}
          value={text}
          placeholder={t("fieldTag")}
          aria-label={t("fieldTag")}
          onChange={(e) => setText(e.target.value)}
          className="mb-1 w-full rounded-md bg-hover px-2.5 py-1.5 outline-none placeholder:text-faint"
        />
      </form>
      {offered.length === 0 ? (
        <p className="px-2.5 py-1.5 text-faint">{t("noTagsHere")}</p>
      ) : (
        <Rows label={t("fieldTag")}>
          {offered.map((one) => (
            <Row key={one} onPick={() => onName(one)}>
              # {one}
            </Row>
          ))}
        </Rows>
      )}
    </>
  );
}

const civil = (at: string): string => `${at.slice(0, 16).replace(" ", "T")}:00`;

const CADENCES = [
  { every: 1, unit: "day" },
  { every: 1, unit: "week" },
  { every: 2, unit: "week" },
  { every: 1, unit: "month" },
  { every: 1, unit: "year" },
] as const;

const fieldOf = (slot: "date" | "deadline"): "fieldDate" | "fieldDeadline" =>
  slot === "date" ? "fieldDate" : "fieldDeadline";
