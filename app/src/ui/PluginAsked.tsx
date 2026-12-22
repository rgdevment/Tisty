import type { Asked, Places, Warning } from "../api/pluginKeeping";
import { fill, t } from "../locales";
import { CLASS_WORD, canOf, mustPick, reachSaid, warnSaid, warnTitle } from "../plugins/keeping";

const TONE: Record<Asked["class"], string> = {
  minimal: "text-faint",
  medium: "text-soft",
  risky: "text-hue-amber",
  critical: "text-urgent",
};

export function Badge({ asked }: { asked: Asked }) {
  return (
    <span className={`shrink-0 text-[11.5px] font-medium ${TONE[asked.class]}`}>
      {t(CLASS_WORD[asked.class])}
    </span>
  );
}

interface Props {
  asked: Asked;
  places?: Places | null;
  picked?: string;
  onPick?: (id: string) => void;
  /** A dialog that already names the permission shows only what is behind it. */
  titled?: boolean;
  below?: React.ReactNode;
  children?: React.ReactNode;
}

export default function PluginAsked({
  asked,
  places,
  picked,
  onPick,
  titled,
  below,
  children,
}: Props) {
  const reach = asked.within ? undefined : reachSaid(asked);
  const choices = asked.chosen === "list" ? places?.lists : places?.folders;
  const gone = asked.within && choices && !choices.some((one) => one.id === asked.within);
  const within = asked.within && choices?.find((one) => one.id === asked.within);
  return (
    <li
      data-permission={asked.id}
      data-reach={asked.key}
      className={`flex items-start gap-3 ${titled ? "" : "border-b border-hair py-2"}`}
    >
      <span className="min-w-0 flex-1">
        {titled ? (
          <Badge asked={asked} />
        ) : (
          <span className="block text-[13px]">{canOf(asked.id)}</span>
        )}
        {reach && <span className="block text-[11.5px] text-faint">{reach}</span>}
        {asked.why && (
          <span data-why className="mt-0.5 block break-words text-[11.5px] text-soft">
            {t("pluginWhySaid")} <q className="italic">{asked.why}</q>
          </span>
        )}
        {within && (
          <span className="block text-[11.5px] text-faint">
            {fill("pluginScopeWithin", within.name)}
          </span>
        )}
        {gone && (
          <span className="block text-[11.5px] text-urgent">{t("pluginScopeGoneShort")}</span>
        )}
        {onPick && asked.chosen && choices && (
          <label className="mt-1 flex items-center gap-2 text-[11.5px] text-soft">
            {t(asked.chosen === "list" ? "pluginScopeList" : "pluginScopeFolder")}
            <select
              value={picked ?? ""}
              onChange={(event) => onPick(event.target.value)}
              className="min-w-0 flex-1 rounded-md border border-line bg-bg px-1.5 py-0.5 text-[12.5px]"
            >
              <option value="" disabled={mustPick(asked)}>
                {mustPick(asked)
                  ? t("pluginScopePick")
                  : t(asked.chosen === "list" ? "pluginScopeEveryList" : "pluginScopeEveryFolder")}
              </option>
              {choices.map((one) => (
                <option key={one.id} value={one.id}>
                  {one.name}
                </option>
              ))}
            </select>
          </label>
        )}
        {below}
      </span>
      {!titled && <Badge asked={asked} />}
      {children}
    </li>
  );
}

export function PluginMayLeave() {
  return (
    <p role="alert" className="mt-3 text-[12.5px] leading-relaxed text-hue-amber">
      {t("pluginSheetLeaves")}
    </p>
  );
}

interface WarnedProps {
  warning: Warning;
  read: boolean;
  onRead: (read: boolean) => void;
  named?: boolean;
  alone?: boolean;
  titled?: boolean;
}

export function PluginWarned({ warning, read, onRead, named, alone, titled }: WarnedProps) {
  return (
    <div
      role="alert"
      className={`mt-3 rounded-[10px] border px-3 py-2 text-[12.5px] leading-relaxed ${
        warning.class === "critical" ? "border-urgent/40" : "border-hue-amber/40"
      }`}
    >
      {!titled && <span className="block font-semibold">{t(warnTitle(warning))}</span>}
      <span className="block text-soft">{t(warnSaid(warning))}</span>
      {named && <span className="block text-soft">{warning.ids.map(canOf).join(" · ")}</span>}
      <label className="mt-2 flex items-center gap-2 text-[13px]">
        <input type="checkbox" checked={read} onChange={(event) => onRead(event.target.checked)} />
        {alone ? fill("pluginWarnAccept", warning.ids.map(canOf).join(" · ")) : t("pluginWarnRead")}
      </label>
    </div>
  );
}
