import { open } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useState } from "react";
import { onTold } from "../api/events";
import {
  type Away,
  type Listed,
  type Card as Looked,
  type PausedUpdate,
  type Places,
  pluginConfigure,
  pluginDrawsMermaid,
  pluginForget,
  pluginLook,
  pluginPlaces,
  pluginRestore,
  pluginsAway,
  pluginsCommunity,
  pluginsListed,
  pluginsPaused,
  type Row,
} from "../api/pluginKeeping";
import { pluginsResume } from "../api/pluginStart";
import { fill, t } from "../locales";
import { letGo, reopened } from "../plugins/health";
import { useHosted } from "../plugins/host";
import { refusedAs, troubleOf } from "../plugins/keeping";
import MermaidPicker from "../plugins/MermaidPicker";
import Card, { type Word } from "./Card";
import Modal from "./Modal";
import PluginExplorer from "./PluginExplorer";
import PluginInstall from "./PluginInstall";
import PluginStanding from "./PluginStanding";
import { Knob, mild, strong } from "./Rows";

interface Props {
  tell: (word?: Word) => void;
  fail: (word?: Word) => void;
}

interface Refusal {
  code: string;
  about: string | null;
}

export default function Plugins({ tell, fail }: Props) {
  const [listed, setListed] = useState<Listed | null>(null);
  const [away, setAway] = useState<Away[]>([]);
  const [paused, setPaused] = useState<PausedUpdate[]>([]);
  const [places, setPlaces] = useState<Places | null>(null);
  const [card, setCard] = useState<Looked | null>(null);
  const [exploring, setExploring] = useState(false);
  const [refused, setRefused] = useState<Refusal | null>(null);
  const [working, setWorking] = useState(false);

  const look = useCallback(() => {
    pluginsListed()
      .then(setListed)
      .catch((problem) => fail({ card: "plugins", text: troubleOf(problem) }));
    pluginPlaces()
      .then(setPlaces)
      .catch(() => {});
    pluginsAway()
      .then((all) => setAway(all ?? []))
      .catch(() => setAway([]));
    pluginsPaused()
      .then((all) => setPaused(all ?? []))
      .catch(() => setPaused([]));
  }, [fail]);
  useEffect(look, [look]);
  useEffect(() => {
    const heard = onTold("pluginsChanged", look);
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, [look]);

  // An open plugin goes by its own name in the language Tisty speaks; one that is not open, by its record's.
  const opened = useHosted().plugins;
  const spoken = (row: Row): Row => ({
    ...row,
    name: opened.find((one) => one.id === row.id)?.name ?? row.name,
  });

  const doing = (card: "plugins" | "pluginsCommunity", work: Promise<unknown>, said?: string) => {
    setWorking(true);
    work
      .then(() => tell(said ? { card, text: said } : { card, text: t("settingsKept") }))
      .catch((problem) => fail({ card, text: troubleOf(problem) }))
      .finally(() => {
        setWorking(false);
        look();
      });
  };

  const install = async (from: "folder" | "zip") => {
    const at = await open(
      from === "folder"
        ? { directory: true }
        : { multiple: false, filters: [{ name: "Zip", extensions: ["zip"] }] },
    );
    if (typeof at !== "string") return;
    setWorking(true);
    pluginLook(at)
      .then((looked) => (looked.kind === "card" ? setCard(looked) : setRefused(looked)))
      .catch((problem) => fail({ card: "plugins", text: troubleOf(problem) }))
      .finally(() => setWorking(false));
  };

  const resume = (said: string) => doing("plugins", pluginsResume().then(reopened), said);

  // Turned off, their frames stop here and now; turned on, the ones installed open without a restart.
  const allow = async (on: boolean) => {
    const stopped = await pluginsCommunity(on);
    if (on) await reopened();
    else for (const id of stopped) letGo(id);
  };

  const configure = (row: Row) =>
    void pluginConfigure(row.id).catch((problem) =>
      fail({ card: "plugins", text: troubleOf(problem) }),
    );

  const community = listed?.community ?? false;
  // What a plugin may do is asked here, so a plugin's theme never dresses this page or its dialogs.
  return (
    <div className="tisty-own contents" data-testid="plugins-own">
      {exploring && (
        <PluginExplorer
          onClose={() => setExploring(false)}
          onCard={(found) => {
            setExploring(false);
            setCard(found);
          }}
        />
      )}
      {card && (
        <PluginInstall
          card={card}
          places={places}
          onClose={() => {
            setCard(null);
            void pluginForget().catch(() => {});
          }}
          onInstalled={(name) => {
            setCard(null);
            doing("plugins", reopened(), fill("pluginInstalled", name));
          }}
        />
      )}
      {refused && (
        <Modal title={t("pluginRefusedTitle")} onClose={() => setRefused(null)}>
          <p className="text-[13px] leading-relaxed">{refusedAs(refused.code, refused.about)}</p>
          <div className="mt-5 flex justify-end">
            <button type="button" onClick={() => setRefused(null)} className={strong}>
              {t("close")}
            </button>
          </div>
        </Modal>
      )}

      <Card row="pluginsCommunity" which="pluginsCommunity">
        <div className="flex items-center gap-4">
          <span className="min-w-0 flex-1 text-[12.5px] leading-snug text-faint">
            {t("pluginsCommunityWhy")}
          </span>
          <Knob
            on={community}
            label={t("pluginsCommunity")}
            disabled={!listed || working}
            onPress={() => doing("pluginsCommunity", allow(!community))}
          />
        </div>
      </Card>

      <Card row="pluginsInstalled" which="plugins">
        {listed?.safe && (
          <div role="status" className="mb-3 rounded-[10px] border border-hair px-3 py-2.5">
            <p className="text-[13px] font-semibold">{t("pluginsSafe")}</p>
            <p className="mt-1 text-[12.5px] leading-snug text-soft">
              {listed.safe.suspect
                ? fill("pluginsSafeSuspect", listed.safe.suspect)
                : t("pluginsSafeWhy")}
            </p>
            <button
              type="button"
              onClick={() => resume(t("pluginsResumed"))}
              disabled={working}
              className={`mt-2 ${mild}`}
            >
              {t("pluginsResume")}
            </button>
          </div>
        )}
        <p className="text-[12.5px] leading-snug text-faint">{t("pluginsInstallWhy")}</p>
        <div className="mt-2 flex flex-wrap gap-2">
          <button
            type="button"
            onClick={() => void install("folder")}
            disabled={working}
            className={mild}
          >
            {t("pluginsInstall")}
          </button>
          <button
            type="button"
            onClick={() => void install("zip")}
            disabled={working}
            className={mild}
          >
            {t("pluginsInstallZip")}
          </button>
          <button
            type="button"
            onClick={() => setExploring(true)}
            disabled={working}
            title={t("pluginsExploreWhy")}
            className={mild}
          >
            {t("pluginsExplore")}
          </button>
        </div>
        {listed && listed.plugins.length === 0 && (
          <p className="mt-3 text-[13px] text-faint">{t("pluginsNone")}</p>
        )}
        <MermaidPicker
          plugins={opened}
          working={working}
          onPick={(id) => doing("plugins", pluginDrawsMermaid(id).then(reopened))}
        />
        <ul className="mt-2">
          {listed?.plugins.map(spoken).map((row) => (
            <li
              key={row.id}
              data-plugin={row.id}
              className="mt-2 flex items-start gap-3 rounded-[10px] border border-hair px-3 py-2.5"
            >
              <span className="min-w-0 flex-1">
                <span className="block text-[13px] font-semibold">{row.name}</span>
                <PluginStanding
                  row={row}
                  paused={paused.find((one) => one.id === row.id) ?? null}
                />
              </span>
              <button
                type="button"
                aria-label={fill("pluginConfigureNamed", row.name)}
                onClick={() => configure(row)}
                className={mild}
              >
                {t("pluginConfigure")}
              </button>
            </li>
          ))}
        </ul>
        {away.length > 0 && (
          <>
            <h4 className="mt-4 text-[11.5px] font-semibold text-soft">{t("pluginsAway")}</h4>
            <ul>
              {away.map((one) => (
                <li
                  key={one.id}
                  data-away={one.id}
                  className="mt-2 flex items-center gap-3 rounded-[10px] border border-hair px-3 py-2"
                >
                  <span className="min-w-0 flex-1 text-[13px]">{one.name}</span>
                  <button
                    type="button"
                    onClick={() =>
                      doing(
                        "plugins",
                        pluginRestore(one.id).then(reopened),
                        fill("pluginRestored", one.name),
                      )
                    }
                    disabled={working}
                    className={mild}
                  >
                    {t("pluginRestore")}
                  </button>
                </li>
              ))}
            </ul>
          </>
        )}
      </Card>
    </div>
  );
}
