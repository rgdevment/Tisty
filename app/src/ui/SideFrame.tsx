import {
  type KeyboardEvent,
  type ReactNode,
  type RefObject,
  useEffect,
  useId,
  useRef,
  useState,
} from "react";
import type { RightBar } from "../windowLook";
import Glyph from "./Glyph";
import { tabKeys } from "./tabbing";

export interface SideGroup {
  key: string;
  label: string;
  glyph: string;
  /** What it holds, told where only its icon and name are seen. */
  hint?: string;
  /** Folded to its name while the whole panel is shown at once. */
  folds?: boolean;
  body: ReactNode;
}

export interface SideAct {
  key: string;
  label: string;
  glyph: string;
  hint?: string;
  opensMenu?: boolean;
  busy?: boolean;
  onPick: (at: HTMLElement) => void;
}

interface Props {
  shape: RightBar;
  label: string;
  groups: readonly SideGroup[];
  acts?: readonly SideAct[];
  className?: string;
  /** The column beside a document, which the page's own bar looks for to keep clear of it. */
  ofPaper?: boolean;
  /** It lies over what is open, which had no room to stand aside. */
  over?: boolean;
  children?: ReactNode;
}

export const BLOCK = "side-block pointer-events-auto rounded-[10px]";

const NAMED = "text-[13px] font-semibold text-ink";

type Drawn = Pick<Props, "label" | "groups"> & { acts: readonly SideAct[]; named: string };

export default function SideFrame({
  shape,
  label,
  groups,
  acts = [],
  className = "flex",
  ofPaper,
  over,
  children,
}: Readonly<Props>) {
  const named = useId();
  const Shape = SHAPES[shape];
  return (
    <>
      <aside
        data-beside={ofPaper ? "" : undefined}
        data-side-shape={shape}
        data-over={over ? "" : undefined}
        aria-label={label}
        className={`side-frame pointer-events-none absolute top-[50px] right-3 bottom-3 z-20 flex-col ${
          shape === "rail" ? "w-[68px]" : "w-[300px]"
        } ${className}`}
      >
        <div className="side-pile flex min-h-0 flex-col gap-2">
          <Shape label={label} groups={groups} acts={acts} named={named} />
        </div>
      </aside>
      {/* The panel lets presses through where it is empty, which a dialog inside it would take on. */}
      {children}
    </>
  );
}

function Tabbed({ label, groups, acts, named }: Drawn) {
  const [picked, setPicked] = useState(groups[0]?.key);
  const at = groups.some((one) => one.key === picked) ? picked : groups[0]?.key;
  const keys = groups.map((one) => one.key);
  const tabOf = (key: string) => `${named}-tab-${key}`;
  const panelOf = (key: string) => `${named}-panel-${key}`;
  const moved = tabKeys(keys, false, tabOf, setPicked);
  return (
    <>
      <div
        role="tablist"
        aria-label={label}
        className="side-tabs pointer-events-auto grid shrink-0 auto-cols-fr grid-flow-col gap-0.5 rounded-[10px] p-0.5"
      >
        {groups.map((one) => (
          <button
            key={one.key}
            id={tabOf(one.key)}
            type="button"
            role="tab"
            aria-selected={one.key === at}
            aria-controls={panelOf(one.key)}
            tabIndex={one.key === at ? 0 : -1}
            onClick={() => setPicked(one.key)}
            onKeyDown={(event) => moved(event, one.key)}
            className="truncate rounded-md px-2 py-1 text-[12.5px] text-soft hover:text-ink"
          >
            {one.label}
          </button>
        ))}
      </div>
      {groups.map((one) => (
        <div
          key={one.key}
          id={panelOf(one.key)}
          role="tabpanel"
          aria-labelledby={tabOf(one.key)}
          hidden={one.key !== at}
          className={`scroller min-h-0 ${BLOCK}`}
        >
          {one.body}
        </div>
      ))}
      <Foot acts={acts} />
    </>
  );
}

function Whole({ groups, acts }: Drawn) {
  return (
    <>
      <div className="side-whole scroller pointer-events-auto flex min-h-0 flex-col gap-2 rounded-[10px]">
        {groups.map((one) =>
          one.folds ? (
            <details key={one.key} className={`side-fold shrink-0 ${BLOCK}`}>
              <summary className={`cursor-pointer list-none px-4 py-2.5 ${NAMED}`}>
                {one.label}
              </summary>
              {one.body}
            </details>
          ) : (
            <section key={one.key} aria-label={one.label} className={`shrink-0 ${BLOCK}`}>
              <h3 className={`px-4 pt-3 ${NAMED}`}>{one.label}</h3>
              {one.body}
            </section>
          ),
        )}
      </div>
      <Foot acts={acts} />
    </>
  );
}

const Foot = ({ acts }: { acts: readonly SideAct[] }) =>
  acts.length > 0 && (
    <div className={`side-foot flex shrink-0 flex-wrap gap-x-1 px-2 py-1.5 ${BLOCK}`}>
      {acts.map((one) => (
        <button
          key={one.key}
          type="button"
          title={one.hint}
          aria-haspopup={one.opensMenu ? "menu" : undefined}
          aria-busy={one.busy || undefined}
          onClick={(event) => one.onPick(event.currentTarget)}
          className="flex items-center gap-1.5 rounded-md px-2 py-1 text-[12.5px] text-soft hover:bg-hover hover:text-ink"
        >
          <Glyph name={one.glyph} className="size-[15px]" />
          {one.label}
        </button>
      ))}
    </div>
  );

const LENT = '[role="dialog"], [role="menu"], dialog';

// A press in the page's frame never reaches this document; it only takes the focus from the window.
const useLeft = (open: boolean, frame: RefObject<HTMLElement | null>, onLeft: () => void) => {
  const left = useRef(onLeft);
  left.current = onLeft;
  useEffect(() => {
    if (!open) return;
    const pressed = (event: MouseEvent) => {
      const at = event.target as Element | null;
      if (frame.current?.contains(at) || at?.closest?.(LENT)) return;
      left.current();
    };
    const blurred = () => {
      if (document.activeElement instanceof HTMLIFrameElement) left.current();
    };
    document.addEventListener("mousedown", pressed);
    window.addEventListener("blur", blurred);
    return () => {
      document.removeEventListener("mousedown", pressed);
      window.removeEventListener("blur", blurred);
    };
  }, [open, frame]);
};

function Railed({ label, groups, acts, named }: Drawn) {
  const [opened, setOpened] = useState<string | null>(null);
  const [roving, setRoving] = useState<string | null>(null);
  const frame = useRef<HTMLDivElement>(null);
  const out = useRef<HTMLDivElement>(null);
  const all = [...groups, ...acts].map((one) => one.key);
  const reached = roving && all.includes(roving) ? roving : all[0];
  const shown = groups.find((one) => one.key === opened);
  const buttonOf = (key: string) => `${named}-rail-${key}`;
  const flyout = `${named}-flyout`;
  const moved = tabKeys(all, true, buttonOf, setRoving);
  useLeft(shown !== undefined, frame, () => setOpened(null));
  useEffect(() => {
    if (opened) out.current?.focus({ preventScroll: true });
  }, [opened]);

  const escaped = (event: KeyboardEvent) => {
    if (event.key !== "Escape" || !shown || event.defaultPrevented) return;
    event.preventDefault();
    event.stopPropagation();
    setOpened(null);
    document.getElementById(buttonOf(shown.key))?.focus();
  };
  const seat = (one: SideGroup | SideAct) => ({
    id: buttonOf(one.key),
    type: "button" as const,
    title: one.hint ?? one.label,
    tabIndex: one.key === reached ? 0 : -1,
    onKeyDown: (event: KeyboardEvent<HTMLElement>) => moved(event, one.key),
    onFocus: () => setRoving(one.key),
    className: `flex flex-col items-center gap-1 rounded-md pt-2 pb-1.5 text-[10.5px] hover:bg-hover hover:text-ink ${
      one.key === opened ? "bg-active text-ink" : "text-soft"
    }`,
  });
  const face = (one: SideGroup | SideAct) => (
    <>
      <Glyph name={one.glyph} className="size-[17px]" />
      <span className="max-w-full text-balance text-center leading-tight">{one.label}</span>
    </>
  );

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: it only hears Escape from the controls it holds
    <div ref={frame} onKeyDown={escaped} className="flex min-h-0 flex-col">
      <div
        role="toolbar"
        aria-label={label}
        aria-orientation="vertical"
        className={`scroller flex min-h-0 flex-col gap-1 p-1 ${BLOCK}`}
      >
        {groups.map((one) => (
          <button
            key={one.key}
            {...seat(one)}
            aria-expanded={one.key === opened}
            aria-controls={one.key === opened ? flyout : undefined}
            onClick={() => setOpened(one.key === opened ? null : one.key)}
          >
            {face(one)}
          </button>
        ))}
        {acts.map((one) => (
          <button
            key={one.key}
            {...seat(one)}
            aria-haspopup={one.opensMenu ? "menu" : undefined}
            aria-busy={one.busy || undefined}
            onClick={(event) => {
              setOpened(null);
              one.onPick(event.currentTarget);
            }}
          >
            {face(one)}
          </button>
        ))}
      </div>
      {shown && (
        <section
          ref={out}
          id={flyout}
          tabIndex={-1}
          aria-label={shown.label}
          className="side-flyout scroller pointer-events-auto absolute top-0 right-full mr-2 max-h-full w-[300px] rounded-[10px] shadow-lift-tall outline-none"
        >
          <h3 className={`px-4 pt-3 ${NAMED}`}>{shown.label}</h3>
          {shown.body}
        </section>
      )}
    </div>
  );
}

const SHAPES = { tabs: Tabbed, whole: Whole, rail: Railed };
