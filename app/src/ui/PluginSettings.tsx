import { useEffect, useState } from "react";
import type { PluginSetting } from "tisty-api";
import type { Places } from "../api/pluginKeeping";
import type { OpenPlugin } from "../api/pluginOpened";
import {
  pluginSettingSet,
  pluginSettings,
  type SettingsHeld,
  type SettingValue,
} from "../api/plugins";
import { fill, t } from "../locales";
import { offered, official } from "../plugins/host";
import { queued } from "../saving";
import { Group, Knob } from "./Rows";

interface Props {
  readonly plugin: OpenPlugin | null;
  readonly places: Places | null;
  readonly working: boolean;
  readonly onReady: () => void;
  readonly onSaved: () => void;
  readonly onFailed: (problem: unknown) => void;
}

const field =
  "min-w-0 max-w-[60%] rounded-md border border-line bg-bg px-2 py-1 text-[12.5px] text-ink disabled:opacity-50";

/** A plugin's own settings, drawn by Tisty with its own controls: the plugin only reads what the person chose. */
export default function PluginSettings({
  plugin,
  places,
  working,
  onReady,
  onSaved,
  onFailed,
}: Props) {
  const settings = (plugin && offered(plugin).settings) || [];
  const id = plugin?.id ?? "";
  const [held, setHeld] = useState<SettingsHeld | null>(null);
  const [busy, setBusy] = useState(false);
  const wanted = settings.length > 0;
  useEffect(() => {
    if (!wanted) return onReady();
    let here = true;
    pluginSettings(id)
      .then((now) => here && setHeld(now))
      .catch(() => here && setHeld(null))
      .finally(() => here && onReady());
    return () => {
      here = false;
    };
  }, [id, wanted, onReady]);

  if (!wanted || !held) return null;
  const chose = (setting: string, value: SettingValue) => {
    setBusy(true);
    queued(`plugin:${id}`, () => pluginSettingSet(id, setting, value))
      .then((now) => {
        setHeld(now);
        onSaved();
      })
      .catch(onFailed)
      .finally(() => setBusy(false));
  };
  const off = working || busy;
  return (
    <>
      <Group as="h4" label={t("pluginSettings")} />
      {plugin && !official(plugin) && settings.some((one) => one.kind === "text") && (
        <p className="m-0 py-2 text-[11.5px] text-faint">
          {fill("pluginSettingsTheirs", plugin.name)}
        </p>
      )}
      <ul data-settings={id}>
        {settings.map((one) => (
          <li key={one.id} className="flex items-center gap-3 border-b border-hair py-2">
            <span className="min-w-0 flex-1">
              <span className="block text-[12.5px]">{one.title}</span>
              {one.hint && <span className="block text-[11.5px] text-faint">{one.hint}</span>}
            </span>
            <Control
              setting={one}
              value={held[one.id] ?? null}
              places={places}
              disabled={off}
              onChoose={(value) => chose(one.id, value)}
            />
          </li>
        ))}
      </ul>
    </>
  );
}

interface ControlProps {
  readonly setting: PluginSetting;
  readonly value: SettingValue;
  readonly places: Places | null;
  readonly disabled: boolean;
  readonly onChoose: (value: SettingValue) => void;
}

function Control({ setting, value, places, disabled, onChoose }: ControlProps) {
  switch (setting.kind) {
    case "toggle":
      return (
        <Knob
          on={value === true}
          label={setting.title}
          disabled={disabled}
          onPress={() => onChoose(value !== true)}
        />
      );
    case "choice":
      return (
        <select
          aria-label={setting.title}
          value={typeof value === "string" ? value : setting.default}
          disabled={disabled}
          onChange={(e) => onChoose(e.target.value)}
          className={field}
        >
          {setting.options.map((option) => (
            <option key={option.id} value={option.id}>
              {option.title}
            </option>
          ))}
        </select>
      );
    case "folder":
      return (
        <select
          aria-label={setting.title}
          value={typeof value === "string" ? value : ""}
          disabled={disabled}
          onChange={(e) => onChoose(e.target.value || null)}
          className={field}
        >
          <option value="">{t("pluginSettingFolderNone")}</option>
          {(places?.folders ?? []).map((folder) => (
            <option key={folder.id} value={folder.id}>
              {folder.name}
            </option>
          ))}
        </select>
      );
    case "number":
      return (
        <Typed
          key={String(value)}
          label={setting.title}
          kind="number"
          was={String(typeof value === "number" ? value : setting.default)}
          disabled={disabled}
          bounds={{ min: setting.min, max: setting.max, step: setting.step }}
          onDone={(said) => onChoose(Number(said))}
        />
      );
    case "text":
      return (
        <Typed
          key={String(value)}
          label={setting.title}
          kind="text"
          was={typeof value === "string" ? value : setting.default}
          disabled={disabled}
          onDone={onChoose}
        />
      );
  }
}

interface TypedProps {
  readonly label: string;
  readonly kind: "text" | "number";
  readonly was: string;
  readonly disabled: boolean;
  readonly bounds?: { min: number; max: number; step: number };
  readonly onDone: (said: string) => void;
}

// Kept on leaving the field or on Enter, so a half-typed value is never sent.
function Typed({ label, kind, was, disabled, bounds, onDone }: TypedProps) {
  const [said, setSaid] = useState(was);
  const done = () => {
    if (said !== was) onDone(said);
  };
  return (
    <input
      aria-label={label}
      type={kind}
      value={said}
      disabled={disabled}
      maxLength={kind === "text" ? 200 : undefined}
      {...bounds}
      onChange={(e) => setSaid(e.target.value)}
      onBlur={done}
      onKeyDown={(e) => {
        if (e.key === "Enter") done();
      }}
      className={field}
    />
  );
}
