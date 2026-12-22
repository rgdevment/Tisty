import { useState } from "react";
import type { Asked, Places, Row } from "../api/pluginKeeping";
import { fill, t } from "../locales";
import { canOf, mayLeave, mustPick, warningFor } from "../plugins/keeping";
import Modal from "./Modal";
import PluginAsked, { PluginMayLeave, PluginWarned } from "./PluginAsked";
import { Knob, mild, strong } from "./Rows";

interface Props {
  readonly row: Row;
  readonly places: Places | null;
  readonly working: boolean;
  readonly onTurn: (asked: Asked, on: boolean) => void;
}

export default function PluginPermissions({ row, places, working, onTurn }: Props) {
  return (
    <>
      <TurnedOff
        title={t("pluginAsksRequired")}
        all={row.off.filter((one) => one.required)}
        working={working}
        onTurn={onTurn}
      />
      {row.granted.length > 0 && (
        <>
          <h4 className="mt-2 text-[11.5px] font-semibold text-soft">{t("pluginGranted")}</h4>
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
        onTurn={onTurn}
      />
    </>
  );
}

interface TurnedOffProps {
  title: string;
  all: Asked[];
  working: boolean;
  onTurn: (asked: Asked, on: boolean) => void;
}

function TurnedOff({ title, all, working, onTurn }: TurnedOffProps) {
  if (all.length === 0) return null;
  return (
    <>
      <h4 className="mt-2 text-[11.5px] font-semibold text-soft">{title}</h4>
      <ul>
        {all.map((asked) => (
          <PluginAsked key={asked.key} asked={asked}>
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
    <Modal title={fill("pluginAllowTitle", canOf(asked.id))} onClose={onClose}>
      <p className="text-[12.5px] text-faint">{row.name}</p>
      <ul>
        <PluginAsked asked={asked} places={places} picked={picked} onPick={setPicked} />
      </ul>
      {mayLeave([...row.granted, asked]) && <PluginMayLeave />}
      {warning && <PluginWarned warning={warning} read={read} onRead={setRead} />}
      <div className="mt-5 flex justify-end gap-2">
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
