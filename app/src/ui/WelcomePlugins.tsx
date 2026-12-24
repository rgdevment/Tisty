import { useEffect, useRef, useState } from "react";
import { pluginsMet } from "../api/pluginKeeping";
import { syncState } from "../core";
import { COMMUNITY_PLUGINS } from "../featureFlags";
import { t } from "../locales";
import { OFFICIAL_ICONS } from "../officialIcons";
import Glyph from "./Glyph";
import Modal from "./Modal";
import { Dots } from "./WelcomeAgents";

const FIVE = [
  ["diary", "welcomePluginDiary", "welcomePluginDiaryWhy"],
  ["ideas", "welcomePluginIdeas", "welcomePluginIdeasWhy"],
  ["brainsty", "welcomePluginBrain", "welcomePluginBrainWhy"],
  ["diagrams", "welcomePluginDiagrams", "welcomePluginDiagramsWhy"],
  ["agents", "welcomePluginAgents", "welcomePluginAgentsWhy"],
] as const;

interface Props {
  /** Where the welcome stands; without it, the step is shown alone to who had already been welcomed. */
  readonly path?: { readonly at: number; readonly steps: readonly string[] };
  readonly onBack?: () => void;
  readonly onNext: () => void;
}

export default function WelcomePlugins({ path, onBack, onNext }: Props) {
  const go = useRef<HTMLButtonElement>(null);
  const next = () => {
    void pluginsMet().catch(() => undefined);
    onNext();
  };
  return (
    <Modal
      title={t("welcomePlugins")}
      first={go}
      uncalled={!path}
      onClose={path ? undefined : next}
    >
      {path && <Dots at={path.at} steps={path.steps} />}
      <p className="mt-3 text-[12.5px] leading-relaxed text-soft">{t("welcomePluginsWhy")}</p>
      {!path && (
        <p className="mt-1.5 text-[12.5px] leading-relaxed text-soft">{t("welcomePluginsSame")}</p>
      )}
      <ul className="mt-5 flex flex-col gap-3">
        {FIVE.map(([id, name, why]) => (
          <li key={name} className="flex items-start gap-2.5">
            <Glyph name={OFFICIAL_ICONS[id]} className="mt-0.5 h-4 w-4 shrink-0 text-soft" />
            <span className="min-w-0">
              <span className="block text-[13px] font-medium">{t(name)}</span>
              <span className="block text-[11.5px] leading-relaxed text-soft">{t(why)}</span>
            </span>
          </li>
        ))}
      </ul>
      {!COMMUNITY_PLUGINS && (
        <p className="mt-5 text-[11.5px] leading-relaxed text-faint">{t("welcomePluginsMore")}</p>
      )}
      <div className="mt-4 flex items-center text-[11.5px]">
        {onBack && (
          <button type="button" onClick={onBack} className="text-faint hover:text-ink">
            {t("welcomeBack")}
          </button>
        )}
        <button
          ref={go}
          type="button"
          data-testid="welcome-plugins-next"
          onClick={next}
          className="ml-auto cursor-pointer rounded-[10px] bg-accent px-3.5 py-2 text-[13px] font-medium text-white hover:opacity-90"
        >
          {t(path ? "welcomeNext" : "gotIt")}
        </button>
      </div>
    </Modal>
  );
}

/** The same step, once, for who answered the welcome before it presented the plugins. */
export function MeetPlugins() {
  const [due, setDue] = useState(false);
  useEffect(() => {
    syncState()
      // Under a dialog that opened by itself, it waits for the next start: one at a time.
      .then((state) => setDue(state.meetsPlugins && !document.querySelector('[role="dialog"]')))
      .catch(() => undefined);
  }, []);
  return due ? <WelcomePlugins onNext={() => setDue(false)} /> : null;
}
