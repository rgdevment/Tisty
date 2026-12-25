import { useRef, useState } from "react";
import type { Ahead, PausedUpdate, Row } from "../api/pluginKeeping";
import { fill, t } from "../locales";
import { OFFICIAL_ICONS } from "../officialIcons";
import { isOn, madeBy, mayTurn, shutFor } from "../plugins/keeping";
import { filedUnder, installedFor, NOTHING_SOUGHT, whyOf } from "../plugins/sifting";
import Glyph from "./Glyph";
import Menu from "./Menu";
import type { Anchor } from "./menuKeys";
import PluginElsewhere from "./PluginElsewhere";
import PluginMark from "./PluginMark";
import PluginSift from "./PluginSift";
import { Told } from "./PluginStanding";
import { Knob, mild, off } from "./Rows";
import { searchField } from "./searchField";

const iconOf = (row: Row): string =>
  (row.official && (OFFICIAL_ICONS as Readonly<Record<string, string>>)[row.id]) ||
  row.says?.icon ||
  "puzzle";
const MENU_WIDE = 210;

export interface Acts {
  readonly onTurn: (row: Row, on: boolean) => void;
  readonly onConfigure: (row: Row) => void;
  readonly onRemove: (row: Row) => void;
  readonly onUpdate: (row: Row) => void;
}

interface Props extends Acts {
  readonly rows: readonly Row[];
  readonly paused: readonly PausedUpdate[];
  /** The ones with a newer version in the directory. */
  readonly ahead: readonly Ahead[];
  /** The one whose newer version is being downloaded. */
  readonly bringing?: string | null;
  readonly working: boolean;
  /** While the ones of the community are not let in, each still shows how it will stand. */
  readonly community: boolean;
  readonly children?: React.ReactNode;
}

export default function PluginRows({ rows, paused, children, ...rest }: Props) {
  if (rows.length === 0 && !children) return null;
  return (
    <ul className="border-t border-hair">
      {rows.map((row) => (
        <PluginRow
          key={row.id}
          row={row}
          paused={paused.find((one) => one.id === row.id) ?? null}
          {...rest}
        />
      ))}
      {children}
    </ul>
  );
}

interface RowProps extends Omit<Props, "rows" | "paused" | "children"> {
  readonly row: Row;
  readonly paused: PausedUpdate | null;
}

const saidBy = (row: Row): string => {
  const from =
    row.provenance === "loose"
      ? t("pluginFromHere")
      : row.says && `${madeBy({ ...row, ...row.says }).replace(/\.$/, "")}.`;
  return [whyOf(row), row.official ? null : from].filter(Boolean).join(" ");
};

function PluginRow(props: RowProps) {
  const { row, paused, ahead, bringing, working, community } = props;
  const { onTurn, onConfigure, onRemove, onUpdate } = props;
  const still = !community && !row.official;
  // The one that came with Tisty is answered first: until then it stays closed.
  const newer = still || paused ? undefined : ahead.find((one) => one.id === row.id);
  const on = still ? row.turnedOff !== true : isOn(row, paused);
  const why = still ? [] : shutFor(row, paused).filter((one) => one.state !== "pluginTurnedOff");
  return (
    <li>
      <div data-line="" data-item="" data-plugin={row.id} className="border-b border-hair py-2.5">
        <div className="flex items-center gap-3">
          <Glyph name={iconOf(row)} className={`size-4 ${on ? "text-soft" : "text-faint"}`} />
          <span className="min-w-0 flex-1">
            <span className="flex flex-wrap items-baseline gap-x-2 text-[13px] font-medium">
              <span className="min-w-0 [overflow-wrap:anywhere]">{row.name}</span>
              {row.why !== "unbacked" && (
                <PluginMark official={row.official} from={row.provenance} />
              )}
            </span>
            <span className="mt-px block text-[12.5px] leading-snug text-faint empty:hidden">
              {saidBy(row)}
            </span>
            {why.map((one) => (
              <Told key={`${one.state} ${one.why}`} {...one} />
            ))}
            {!still && !newer && <PluginElsewhere row={row} paused={paused} />}
            {newer && (
              <span role="status" className="mt-1 block text-[11.5px] leading-relaxed text-soft">
                <span className="font-semibold text-accent">
                  {fill("pluginAhead", newer.version)}
                </span>
                {newer.asks !== null &&
                  ` · ${t(newer.asks ? "pluginAheadMore" : "pluginAheadSame")}`}
              </span>
            )}
          </span>
          <span className="flex shrink-0 items-center gap-2">
            {paused && !still && (
              <button
                type="button"
                aria-label={fill("pluginUpdateLookNamed", row.name)}
                onClick={() => onUpdate(row)}
                disabled={working}
                className={mild}
              >
                {t("pluginPausedLook")}
              </button>
            )}
            {newer && (
              <button
                type="button"
                aria-label={
                  bringing === row.id
                    ? undefined
                    : fill(newer.asks ? "pluginUpdateLookNamed" : "pluginUpdateNamed", row.name)
                }
                aria-busy={bringing === row.id}
                onClick={() => onUpdate(row)}
                disabled={working}
                className={mild}
              >
                {t(
                  bringing === row.id
                    ? "helpPicturesBringing"
                    : newer.asks
                      ? "pluginPausedLook"
                      : "pluginUpdate",
                )}
              </button>
            )}
            <More row={row} working={working} onConfigure={onConfigure} onRemove={onRemove} />
            <Knob
              on={on}
              label={row.name}
              disabled={working || still || !mayTurn(row, paused)}
              onPress={() => onTurn(row, !on)}
            />
          </span>
        </div>
      </div>
    </li>
  );
}

type MoreProps = Pick<RowProps, "row" | "working" | "onConfigure" | "onRemove">;

function More({ row, working, onConfigure, onRemove }: MoreProps) {
  const button = useRef<HTMLButtonElement>(null);
  const [at, setAt] = useState<Anchor | null>(null);
  const said = fill("pluginMore", row.name);
  const open = () => {
    const box = button.current?.getBoundingClientRect();
    if (box)
      setAt((was) =>
        was
          ? null
          : { x: box.right - MENU_WIDE, y: box.bottom + 4, top: box.top, right: box.right },
      );
  };
  return (
    <>
      <button
        ref={button}
        type="button"
        aria-label={said}
        aria-haspopup="menu"
        aria-expanded={at !== null}
        disabled={working}
        onClick={open}
        className={`grid size-7 place-items-center rounded-md hover:bg-hover hover:text-ink ${
          at ? "bg-hover text-ink" : "text-faint"
        }`}
      >
        <Glyph name="more" />
      </button>
      {at && (
        <Menu
          at={at}
          label={said}
          wide={MENU_WIDE}
          choices={[
            {
              key: "configure",
              label: t("pluginConfigure"),
              glyph: "settings",
              onPick: () => onConfigure(row),
            },
            {
              key: "remove",
              label: t("pluginRemove"),
              icon: "✕",
              danger: true,
              apart: true,
              onPick: () => onRemove(row),
            },
          ]}
          onClose={() => setAt(null)}
        />
      )}
    </>
  );
}

// Past this many they can be searched, and the ones turned off go under one line, so what is on stays in sight.
const FOLD_PAST = 8;

export function PluginsSifted({ rows, ...rest }: Props) {
  const [sought, setSought] = useState(NOTHING_SOUGHT);
  if (rows.length <= FOLD_PAST) return <PluginRows rows={rows} {...rest} />;
  const all = sought.asked.trim() === "" && sought.category === null;
  const found = installedFor(rows, sought);
  return (
    <>
      <div data-sift="" className="mb-3 flex items-center gap-2">
        <input
          {...searchField}
          type="search"
          value={sought.asked}
          onChange={(event) => setSought({ ...sought, asked: event.target.value })}
          placeholder={t("pluginsFind")}
          aria-label={t("pluginsFind")}
          className={`min-w-0 flex-1 rounded-[10px] border border-line bg-bg px-3 py-1.5 text-[13px] ${off}`}
        />
        <PluginSift
          sought={sought}
          onSought={setSought}
          filed={filedUnder(rows.map((row) => ({ ...row, categories: row.says?.categories })))}
        />
      </div>
      {all ? <PluginsFolded rows={rows} {...rest} /> : <PluginRows rows={found} {...rest} />}
      {found.length === 0 && (
        <p role="status" className="ml-1 text-[12.5px] text-faint">
          {t("explorerNone")}
        </p>
      )}
    </>
  );
}

function PluginsFolded({ rows, paused, ...rest }: Props) {
  const [open, setOpen] = useState(false);
  const quiet = (row: Row) =>
    row.turnedOff === true &&
    shutFor(row, paused.find((one) => one.id === row.id) ?? null).every(
      (one) => one.state === "pluginTurnedOff",
    );
  const resting = rows.filter(quiet);
  if (resting.length < 2) return <PluginRows rows={rows} paused={paused} {...rest} />;
  return (
    <PluginRows rows={rows.filter((row) => !resting.includes(row))} paused={paused} {...rest}>
      <li>
        <div data-line="" data-item="" data-folded="" className="border-b border-hair py-2.5">
          <div className="flex items-center gap-3">
            <button
              type="button"
              aria-expanded={open}
              onClick={() => setOpen(!open)}
              className="flex min-w-0 flex-1 items-center gap-3 rounded-md text-left text-[13px] font-medium"
            >
              <Glyph
                name="chevron"
                className={`size-4 text-faint transition-transform motion-reduce:transition-none ${open ? "" : "-rotate-90"}`}
              />
              {fill("pluginsOff", String(resting.length))}
            </button>
            {!open && <span className="text-[12.5px] text-faint">{t("pluginsOffWhy")}</span>}
          </div>
        </div>
      </li>
      {open && resting.map((row) => <PluginRow key={row.id} row={row} paused={null} {...rest} />)}
    </PluginRows>
  );
}
