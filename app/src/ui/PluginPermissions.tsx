import { useEffect, useRef, useState } from "react";
import type { Asked, Places, Row } from "../api/pluginKeeping";
import { t } from "../locales";
import { allowing, canOf, mayLeave, mustPick, warningFor } from "../plugins/keeping";
import Modal from "./Modal";
import PluginAsked, { PluginMayLeave, PluginWarned } from "./PluginAsked";
import PluginTerms from "./PluginTerms";
import { Group, Knob, mild, strong } from "./Rows";

export interface Pointed {
  readonly permission: string;
}

interface Props {
  readonly row: Row;
  readonly places: Places | null;
  readonly working: boolean;
  readonly pointed: Pointed | null;
  readonly onTurn: (asked: Asked, on: boolean) => void;
}

export default function PluginPermissions({ row, places, working, pointed, onTurn }: Props) {
  const box = useRef<HTMLDivElement>(null);
  const marked = pointed && row.off.find((one) => one.id === pointed.permission)?.key;
  useEffect(() => {
    if (!pointed || !marked) return;
    const at = box.current?.querySelector<HTMLElement>("[data-pointed]");
    at?.scrollIntoView({ block: "center" });
    at?.querySelector<HTMLElement>("[role=switch]")?.focus({ preventScroll: true });
  }, [pointed, marked]);
  return (
    <div ref={box}>
      <TurnedOff
        title={t("pluginAsksRequired")}
        all={row.off.filter((one) => one.required)}
        working={working}
        marked={marked}
        onTurn={onTurn}
      />
      {row.granted.length > 0 && (
        <>
          <Group as="h4" label={t("pluginGranted")} />
          <ul>
            {row.granted.map((asked) => (
              <PluginAsked key={asked.key} asked={asked} places={places}>
                <Needed asked={asked} />
                <Knob
                  on
                  label={canOf(asked.id)}
                  disabled={working}
                  onPress={() => onTurn(asked, false)}
                />
              </PluginAsked>
            ))}
          </ul>
        </>
      )}
      <TurnedOff
        title={t("pluginOffered")}
        all={row.off.filter((one) => !one.required)}
        working={working}
        marked={marked}
        onTurn={onTurn}
      />
    </div>
  );
}

interface TurnedOffProps {
  title: string;
  all: Asked[];
  working: boolean;
  marked?: string | null;
  onTurn: (asked: Asked, on: boolean) => void;
}

function TurnedOff({ title, all, working, marked, onTurn }: TurnedOffProps) {
  if (all.length === 0) return null;
  return (
    <>
      <Group as="h4" label={title} />
      <ul>
        {all.map((asked) => (
          <PluginAsked key={asked.key} asked={asked} pointed={asked.key === marked}>
            <Needed asked={asked} />
            <Knob
              on={false}
              label={canOf(asked.id)}
              disabled={working}
              onPress={() => onTurn(asked, true)}
            />
          </PluginAsked>
        ))}
      </ul>
    </>
  );
}

function Needed({ asked }: { asked: Asked }) {
  if (!asked.required) return null;
  return <span className="shrink-0 text-[11.5px] text-faint">{t("pluginRequired")}</span>;
}

interface AllowingProps {
  row: Row;
  asked: Asked;
  places: Places | null;
  onClose: () => void;
  onAllow: (read: boolean, within?: string) => void;
}

export function Allowing({ row, asked, places, onClose, onAllow }: AllowingProps) {
  const warning = warningFor(row.official, asked);
  const [read, setRead] = useState(false);
  const [picked, setPicked] = useState<string>();
  const ready = (!warning || read) && (!mustPick(asked) || Boolean(picked));
  return (
    <Modal title={allowing(row.name, asked.id)} onClose={onClose}>
      <ul>
        <PluginAsked asked={asked} places={places} picked={picked} onPick={setPicked} titled />
      </ul>
      {mayLeave([...row.granted, asked]) && <PluginMayLeave />}
      {warning && <PluginWarned warning={warning} read={read} onRead={setRead} />}
      <div className="mt-5 flex items-center justify-end gap-2">
        {warning && (
          <span className="min-w-0 flex-1">
            <PluginTerms />
          </span>
        )}
        <button type="button" onClick={onClose} className={mild}>
          {t("cancel")}
        </button>
        <button
          type="button"
          onClick={() => onAllow(Boolean(warning) && read, picked)}
          disabled={!ready}
          className={strong}
        >
          {t("pluginAllow")}
        </button>
      </div>
    </Modal>
  );
}
