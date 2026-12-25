import { useRef } from "react";
import { createPortal } from "react-dom";
import { fill, t } from "../locales";
import Modal from "./Modal";
import PluginTerms from "./PluginTerms";
import { mild, strong } from "./Rows";

interface Props {
  readonly name: string;
  readonly onClose: () => void;
  readonly onInstall: () => void;
  readonly updating?: boolean;
}

/** The last thing asked before a plugin nobody reviewed comes in: Enter and the main button go back. */
export default function PluginLastWarning({ name, onClose, onInstall, updating }: Props) {
  const no = useRef<HTMLButtonElement>(null);
  return createPortal(
    <Modal title={t("sureTitle")} first={no} onClose={onClose}>
      <p className="px-1 text-[13px] leading-relaxed whitespace-pre-line text-soft">
        {fill(updating ? "pluginUpdateWarning" : "pluginLastWarning", name)}
      </p>
      <div className="mt-4 flex flex-wrap items-center justify-end gap-2">
        <span className="min-w-0 flex-1 px-1">
          <PluginTerms />
        </span>
        <button type="button" onClick={onInstall} className={mild}>
          {t(updating ? "pluginUpdateAnyway" : "pluginInstallAnyway")}
        </button>
        <button ref={no} type="button" onClick={onClose} className={strong}>
          {t("cancel")}
        </button>
      </div>
    </Modal>,
    document.body,
  );
}
