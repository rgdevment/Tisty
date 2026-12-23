import { useState } from "react";
import type { Asked, PausedUpdate, Places } from "../api/pluginKeeping";
import { fill, t } from "../locales";
import { kept, mayLeave, placed } from "../plugins/keeping";
import Modal from "./Modal";
import PluginAsked, { PluginMayLeave } from "./PluginAsked";
import { mild, strong } from "./Rows";

interface Props {
  readonly update: PausedUpdate;
  readonly name: string;
  readonly places: Places | null;
  readonly has: readonly Asked[];
  readonly onClose: () => void;
  readonly onAllow: (within: Record<string, string>) => void;
}

/** What the new version of a plugin asks for and the person has not approved: all of it, or it stays closed. */
export default function PluginPaused({ update, name, places, has, onClose, onAllow }: Props) {
  const [within, setWithin] = useState<Record<string, string>>({});
  return (
    <Modal
      title={fill("pluginPausedTitle", name)}
      onClose={onClose}
      foot={
        <div className="flex justify-end gap-2">
          <button type="button" onClick={onClose} className={mild}>
            {t("cancel")}
          </button>
          <button
            type="button"
            onClick={() => onAllow(kept(update.asks, within))}
            disabled={!placed(update.asks, within)}
            className={strong}
          >
            {t("pluginPausedAllow")}
          </button>
        </div>
      }
    >
      <p className="text-[12.5px] text-faint">{fill("pluginVersion", update.version)}</p>
      <ul className="mt-2">
        {update.asks.map((one) => (
          <PluginAsked
            key={one.key}
            asked={one}
            places={places}
            picked={within[one.key]}
            onPick={(place) => setWithin((was) => ({ ...was, [one.key]: place }))}
          />
        ))}
      </ul>
      {mayLeave([...has, ...update.asks]) && <PluginMayLeave />}
      <p className="mt-3 text-[12.5px] text-faint">{t("pluginPausedStays")}</p>
    </Modal>
  );
}
