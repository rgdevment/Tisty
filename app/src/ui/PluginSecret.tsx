import { type FormEvent, useState } from "react";
import { t } from "../locales";
import { mild } from "./Rows";
import { field } from "./settingField";

interface Props {
  readonly label: string;
  readonly saved: boolean;
  readonly disabled: boolean;
  /** Keeps what was written, or lets go of what there is with null. It answers whether that was done. */
  readonly onKeep: (value: string | null) => Promise<boolean>;
}

/** Something the person gives Tisty to send for a plugin: written once, and never drawn again. */
export default function PluginSecret({ label, saved, disabled, onKeep }: Props) {
  const [changing, setChanging] = useState(false);
  const [said, setSaid] = useState("");

  const close = () => {
    setSaid("");
    setChanging(false);
  };
  const keep = async (e: FormEvent) => {
    e.preventDefault();
    if (said.trim() && (await onKeep(said))) close();
  };

  if (saved && !changing)
    return (
      <span className="flex shrink-0 items-center gap-2">
        <span className="text-[12.5px] text-faint">{t("pluginSecretSaved")}</span>
        <button
          type="button"
          aria-label={`${t("pluginSecretChange")}: ${label}`}
          disabled={disabled}
          onClick={() => setChanging(true)}
          className={mild}
        >
          {t("pluginSecretChange")}
        </button>
        <button
          type="button"
          aria-label={`${t("remove")}: ${label}`}
          disabled={disabled}
          onClick={() => void onKeep(null)}
          className={mild}
        >
          {t("remove")}
        </button>
      </span>
    );
  // Kept only when the person says so: leaving the field with half a key in it keeps nothing.
  return (
    <form
      onSubmit={(e) => void keep(e)}
      className="flex min-w-0 max-w-[60%] flex-wrap items-center justify-end gap-2"
    >
      <input
        type="password"
        aria-label={label}
        value={said}
        disabled={disabled}
        autoComplete="off"
        autoCorrect="off"
        autoCapitalize="off"
        spellCheck={false}
        autoFocus={changing}
        onChange={(e) => setSaid(e.target.value)}
        className={`${field} max-w-full flex-1`}
      />
      <button type="submit" disabled={disabled || !said.trim()} className={mild}>
        {t("saveIt")}
      </button>
      {changing && (
        <button type="button" disabled={disabled} onClick={close} className={mild}>
          {t("cancel")}
        </button>
      )}
    </form>
  );
}
