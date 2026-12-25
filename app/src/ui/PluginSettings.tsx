import { useEffect, useState } from "react";
import type { PluginSetting } from "tisty-api";
import type { Place, Places } from "../api/pluginKeeping";
import type { OpenPlugin } from "../api/pluginOpened";
import {
  pluginSecretSet,
  pluginSettingLists,
  pluginSettingSet,
  pluginSettings,
  type SettingsHeld,
  type SettingValue,
} from "../api/plugins";
import { fill, t } from "../locales";
import { offered, official } from "../plugins/host";
import { queued } from "../saving";
import PluginSecret from "./PluginSecret";
import { Group, Knob } from "./Rows";
import { field } from "./settingField";

interface Props {
  readonly plugin: OpenPlugin | null;
  readonly places: Places | null;
  readonly working: boolean;
  readonly onReady: () => void;
  readonly onSaved: () => void;
  readonly onFailed: (problem: unknown) => void;
}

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
  const [reached, setReached] = useState<readonly string[]>([]);
  const wanted = settings.length > 0;
  const listed = settings.some((one) => one.kind === "list");
  const keys = settings.some((one) => one.kind === "secret");
  // An update approved with the window open asks for others, or for a secret of another host.
  const asked = JSON.stringify(settings);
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
  }, [id, wanted, asked, onReady]);

  // Read again with the places, which change with what the plugin may reach.
  useEffect(() => {
    if (!listed) return;
    let here = true;
    pluginSettingLists(id)
      .then((lists) => here && setReached(lists))
      .catch(() => here && setReached([]));
    return () => {
      here = false;
    };
  }, [id, listed, places]);

  if (!wanted || !held) return null;
  const keeping = (work: () => Promise<SettingsHeld>): Promise<boolean> => {
    setBusy(true);
    return queued(`plugin:${id}`, work)
      .then((now) => {
        setHeld(now);
        onSaved();
        return true;
      })
      .catch((problem) => {
        onFailed(problem);
        return false;
      })
      .finally(() => setBusy(false));
  };
  const chose = (setting: string, value: SettingValue) =>
    void keeping(() => pluginSettingSet(id, setting, value));
  const lists = (places?.lists ?? []).filter((one) => reached.includes(one.id));
  const off = working || busy;
  return (
    <>
      <Group as="h4" label={t("pluginSettings")} />
      {plugin && !official(plugin) && settings.some((one) => one.kind === "text") && (
        <p className="m-0 py-2 text-[11.5px] text-faint">
          {fill(keys ? "pluginSettingsTheirsKeys" : "pluginSettingsTheirs", plugin.name)}
        </p>
      )}
      <ul data-settings={id}>
        {settings.map((one) => (
          <li key={one.id} className="flex items-center gap-3 border-b border-hair py-2">
            <span className="min-w-0 flex-1">
              <span className="block text-[12.5px]">{one.title}</span>
              {one.hint && <span className="block text-[11.5px] text-faint">{one.hint}</span>}
              {one.kind === "secret" && (
                <span className="block text-[11.5px] text-faint">
                  {fill("pluginSecretWhy", plugin?.name ?? id, one.host)}
                </span>
              )}
            </span>
            {one.kind === "secret" ? (
              <PluginSecret
                key={one.host}
                label={one.title}
                saved={held[one.id] === true}
                disabled={off}
                onKeep={(value) => keeping(() => pluginSecretSet(id, one.id, value))}
              />
            ) : (
              <Control
                setting={one}
                value={held[one.id] ?? null}
                folders={places?.folders ?? []}
                lists={lists}
                disabled={off}
                onChoose={(value) => chose(one.id, value)}
              />
            )}
          </li>
        ))}
      </ul>
    </>
  );
}

interface ControlProps {
  readonly setting: Exclude<PluginSetting, { kind: "secret" }>;
  readonly value: SettingValue;
  readonly folders: readonly Place[];
  readonly lists: readonly Place[];
  readonly disabled: boolean;
  readonly onChoose: (value: SettingValue) => void;
}

function Control({ setting, value, folders, lists, disabled, onChoose }: ControlProps) {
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
    case "list":
      return (
        <select
          aria-label={setting.title}
          value={typeof value === "string" ? value : ""}
          disabled={disabled}
          onChange={(e) => onChoose(e.target.value || null)}
          className={field}
        >
          <option value="">
            {t(setting.kind === "list" ? "pluginSettingListNone" : "pluginSettingFolderNone")}
          </option>
          {(setting.kind === "list" ? lists : folders).map((place) => (
            <option key={place.id} value={place.id}>
              {place.name}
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
