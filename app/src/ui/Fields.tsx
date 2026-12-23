import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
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

  const dated = (slot: "date" | "deadline"): Asked => {
    const spec = task[slot];
    return {
      slot,
      name: t(fieldOf(slot)),
      value: spec ? whenLabel(spec, minute) : undefined,
      sheet: (
        <Sheet roomy label={t(fieldOf(slot))} onClose={close}>
          <When
            value={spec?.at.slice(0, 10)}
            clock={spec?.has_time ? spec.at.slice(11, 16) : undefined}
            onPick={(at) => apply(slot === "date" ? { date: at } : { deadline: at })}
            onClear={() => apply(slot === "date" ? { noDate: true } : { noDeadline: true })}
            onClose={close}
          />
        </Sheet>
      ),
    };
  };
  const asked: Asked[] = [
    {
      slot: "list",
      name: t("fieldList"),
      value: list?.name,
      sheet: (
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
      ),
    },
    dated("date"),
    dated("deadline"),
    {
      slot: "priority",
      menu: true,
      name: t("fieldPriority"),
      value: placed(task.priority) ? said(task.priority) : undefined,
      sheet: (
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
      ),
    },
    {
      slot: "repeat",
      menu: true,
      name: t("fieldRepeat"),
      value: task.repeat ? cadence(task.repeat) : undefined,
      sheet: (
        <>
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
                  <Row onPick={() => apply({ repeat: { ...cycle, until: null } })}>
                    {t("noEnd")}
                  </Row>
                )}
                <Row onPick={() => apply({ noRepeat: true })}>{t("endRepeat")}</Row>
              </>
            )}
          </Sheet>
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
        </>
      ),
    },
  ];
  const more: Asked[] = [
    {
      slot: "tags",
      name: t("fieldTag"),
      sheet: (
        <Sheet label={t("fieldTag")} onClose={close}>
          <Naming
            known={known}
            taken={task.tags ?? []}
            onName={(name) => apply({ addTag: name })}
          />
        </Sheet>
      ),
    },
    {
      slot: "recall",
      name: t("reminder"),
      sheet: (
        <Sheet roomy label={t("reminder")} onClose={close}>
          <Recall
            on={task.date ?? task.deadline}
            due={!task.date && !!task.deadline}
            taken={(task.reminders ?? []).map((one) => civil(one.at))}
            onAdd={(at) => apply({ remind: at })}
            onClose={close}
          />
        </Sheet>
      ),
    },
  ];
  const told = asked.filter((one) => one.value !== undefined);
  const toldSaid = told.map((one) => one.slot).join(" ");
  const box = useRef<HTMLDivElement>(null);
  const stood = useRef<string | null>(null);
  // A field given or losing its value changes places, and its button is made anew without the focus it had.
  useLayoutEffect(() => {
    if (open || until || !stood.current || !nowhere()) return;
    box.current?.querySelector<HTMLElement>(`[data-slot="${stood.current}"]`)?.focus();
  }, [toldSaid, open, until]);

  const held = (one: Asked) => (
    <Held key={one.slot} {...one} open={open === one.slot} onOpen={setOpen} />
  );

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: it only keeps which field holds the focus
    <div
      ref={box}
      className="mb-3 text-[12.5px]"
      onFocus={(event) => {
        stood.current = event.target.closest("[data-asked]")?.getAttribute("data-asked") ?? null;
      }}
      onBlur={() => {
        stood.current = null;
      }}
    >
      <div className="mb-1.5 grid grid-cols-[92px_minmax(0,1fr)] items-baseline gap-y-0.5">
        {told.map(held)}
        {task.tags?.length ? (
          <Wearing name={t("fieldTag")}>
            {task.tags.map((tag) => (
              <Worn
                key={tag}
                named={t("fieldTag")}
                label={tag}
                onDrop={() => onPatch({ untag: tag })}
              />
            ))}
          </Wearing>
        ) : null}
        {task.reminders?.length ? (
          <Wearing name={t("reminder")}>
            {task.reminders.map((at) => (
              <Worn
                key={at.at}
                named={t("reminder")}
                label={
                  task.repeat
                    ? [cadence(task.repeat), clockOf(at)].filter(Boolean).join(" · ")
                    : whenLabel(at, minute)
                }
                onDrop={() => onPatch({ unremind: civil(at.at) })}
              />
            ))}
          </Wearing>
        ) : null}
      </div>
      <div className="-mx-1.5 flex flex-wrap items-center gap-x-1">
        {asked.filter((one) => one.value === undefined).map(held)}
        {more.map(held)}
        {(task.date ?? task.deadline) && <Saving task={task.id} onError={onError} />}
      </div>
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
        className={OFFERED}
      >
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

interface Asked {
  slot: Slot;
  name: string;
  /** What it holds; without it, the field is only offered. */
  value?: string;
  menu?: boolean;
  sheet: React.ReactNode;
}

function Held({
  slot,
  name,
  value,
  menu,
  sheet,
  open,
  onOpen,
}: Asked & { open: boolean; onOpen: (slot: Slot | null) => void }) {
  const named = useId();
  const button = (
    <span data-asked={slot} className="relative inline-flex min-w-0">
      <button
        type="button"
        data-slot={slot}
        id={`${named}-value`}
        aria-labelledby={value === undefined ? undefined : `${named} ${named}-value`}
        aria-expanded={open}
        aria-haspopup={menu ? "menu" : "dialog"}
        onClick={() => onOpen(open ? null : slot)}
        className={value === undefined ? OFFERED : `${TOLD} -ml-1.5 text-left hover:bg-hover`}
      >
        {value === undefined && <span aria-hidden="true">+</span>}
        <span className="min-w-0 break-words">{value ?? name}</span>
      </button>
      {open && sheet}
    </span>
  );
  if (value === undefined) return button;
  return (
    <>
      <span id={named} className={NAME}>
        {name}
      </span>
      {button}
    </>
  );
}

const NAME = "text-soft first-letter:uppercase";
const TOLD = "min-w-0 rounded-md px-1.5 py-1 text-ink";
const OFFERED =
  "inline-flex items-center gap-1 rounded-md px-1.5 py-1 text-faint hover:bg-hover hover:text-ink";

const Wearing = ({ name, children }: { name: string; children: React.ReactNode }) => (
  <>
    <span className={NAME}>{name}</span>
    <span className="flex min-w-0 flex-wrap gap-x-3">{children}</span>
  </>
);

const Worn = ({ label, named, onDrop }: { label: string; named: string; onDrop: () => void }) => (
  <span className="inline-flex min-w-0 items-center gap-0.5 py-0.5 text-ink">
    <span className="min-w-0 break-words">{label}</span>
    <button
      type="button"
      aria-label={[t("remove"), named, label].join(" ")}
      onClick={onDrop}
      className="flex size-6 shrink-0 items-center justify-center rounded-md text-faint hover:bg-hover hover:text-ink"
    >
      ×
    </button>
  </span>
);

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
