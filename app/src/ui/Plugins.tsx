import { open } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useState } from "react";
import { onTold } from "../api/events";
import {
  type Ahead,
  type Away,
  directoryInstall,
  type Looked as Judged,
  type Listed,
  type Card as Looked,
  type PausedUpdate,
  type Places,
  pluginConfigure,
  pluginDrawsMermaid,
  pluginForget,
  pluginHide,
  pluginLook,
  pluginPlaces,
  pluginRemove,
  pluginRestore,
  pluginsAhead,
  pluginsAway,
  pluginsCommunity,
  pluginsListed,
  pluginsPaused,
  pluginTurnOff,
  pluginTurnOn,
  type Row,
} from "../api/pluginKeeping";
import { pluginsResume } from "../api/pluginStart";
import { COMMUNITY_PLUGINS } from "../featureFlags";
import { fill, t } from "../locales";
import { letGo, reopened } from "../plugins/health";
import { useHosted } from "../plugins/host";
import { isOn, refusedAs, saidOf, troubleOf } from "../plugins/keeping";
import MermaidPicker from "../plugins/MermaidPicker";
import { NOTHING_NEW, nothingToTell, updated } from "../plugins/updating";
import { sure } from "../sure";
import type { Word } from "./Card";
import Modal from "./Modal";
import PluginExplorer from "./PluginExplorer";
import PluginInstall from "./PluginInstall";
import PluginRows, { PluginsFolded } from "./PluginRows";
import { Feedback, Note, NoteButton } from "./RowNotes";
import { Band, Knob, Line, mild, strong } from "./Rows";
import SettingsBand from "./SettingsBand";

interface Props {
  tell: (word?: Word) => void;
  fail: (word?: Word) => void;
}

type PluginCard = "plugins" | "pluginsAdd" | "pluginsCommunity";

// What is said of one goes where it is listed.
const OTHERS: PluginCard = COMMUNITY_PLUGINS ? "pluginsCommunity" : "plugins";
const cardOf = (row: Row): PluginCard => (row.official ? "plugins" : OTHERS);

interface Refusal {
  code: string;
  about: string | null;
  /** The version that stays, when it was to take its place. */
  keeps?: string;
}

export default function Plugins({ tell, fail }: Props) {
  const [listed, setListed] = useState<Listed | null>(null);
  const [away, setAway] = useState<Away[]>([]);
  const [paused, setPaused] = useState<PausedUpdate[]>([]);
  const [ahead, setAhead] = useState<Ahead[]>([]);
  const [places, setPlaces] = useState<Places | null>(null);
  const [card, setCard] = useState<Looked | null>(null);
  const [exploring, setExploring] = useState(false);
  const [refused, setRefused] = useState<Refusal | null>(null);
  const [working, setWorking] = useState(false);
  const [bringing, setBringing] = useState<string | null>(null);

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
    if (COMMUNITY_PLUGINS)
      pluginsAhead()
        .then((all) => setAhead(all ?? []))
        .catch(() => setAhead([]));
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

  const done = (card: PluginCard, work: Promise<unknown>, said?: string): Promise<void> => {
    setWorking(true);
    return work
      .then(() => tell(said ? { card, text: said } : { card, text: t("settingsKept") }))
      .catch((problem) => fail({ card, text: troubleOf(problem) }))
      .finally(() => {
        setWorking(false);
        look();
      });
  };
  const doing = (...all: Parameters<typeof done>) => void done(...all);

  const install = async (from: "folder" | "zip") => {
    const at = await open(
      from === "folder"
        ? { directory: true }
        : { multiple: false, filters: [{ name: "Zip", extensions: ["zip"] }] },
    );
    if (typeof at !== "string") return;
    setWorking(true);
    pluginLook(at)
      .then((looked) => taken(looked))
      .catch((problem) => fail({ card: "pluginsAdd", text: troubleOf(problem) }))
      .finally(() => setWorking(false));
  };

  const taken = (looked: Judged, keeps?: string) => {
    if (looked.kind !== "card") return setRefused({ ...looked, keeps });
    if (!(looked.replaces && nothingToTell(looked))) return setCard(looked);
    const said = fill("pluginUpdated", saidOf(looked, "name"), looked.version);
    return done(OTHERS, updated(looked, NOTHING_NEW), said);
  };

  const update = (row: Row) => {
    setWorking(true);
    setBringing(row.id);
    directoryInstall(row.id)
      .finally(() => setBringing(null))
      .then((looked) => taken(looked, row.version))
      .catch((problem) => fail({ card: OTHERS, text: troubleOf(problem) }))
      .finally(() => setWorking(false));
  };

  const resume = (said: string) => doing("pluginsAdd", pluginsResume().then(reopened), said);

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

  const stop = (id: string) =>
    pluginTurnOff(id)
      .then(() => letGo(id))
      .then(reopened);
  const turn = (row: Row, on: boolean) => {
    const start = () => (row.failed ? pluginsResume() : pluginTurnOn(row.id)).then(reopened);
    doing(cardOf(row), on ? start() : stop(row.id));
  };
  const remove = async (row: Row) => {
    const said = fill("pluginRemoveSure", row.name);
    if (!(await sure(said, { yes: t("pluginRemove"), no: t("cancel") }))) return;
    doing(OTHERS, pluginRemove(row.id).then(reopened), fill("pluginRemoved", row.name));
  };
  const setAside = (row: Row) =>
    row.official
      ? doing(
          "plugins",
          stop(row.id).then(() => pluginHide(row.id, true)),
          fill(row.turnedOff ? "pluginHid" : "pluginHidOff", row.name),
        )
      : void remove(row);
  // Either way it comes back off, until the person turns it on.
  const show = (one: Row | Away) =>
    doing(
      "plugins",
      "hidden" in one ? pluginHide(one.id, false) : pluginRestore(one.id).then(reopened),
      fill("pluginShown", one.name),
    );

  const community = listed?.community ?? false;
  const rows = listed?.plugins.map(spoken) ?? [];
  const officials = rows.filter((row) => row.official);
  const others = rows.filter((row) => !row.official);
  const running = (row: Row) =>
    community && isOn(row, paused.find((one) => one.id === row.id) ?? null);
  const each = {
    paused,
    ahead,
    bringing,
    working,
    onTurn: turn,
    onConfigure: configure,
    onAway: setAside,
    onUpdate: update,
  };
  // What a plugin may do is asked here, so a plugin's theme never dresses this page or its dialogs.
  return (
    <div className="tisty-own contents" data-testid="plugins-own">
      {exploring && (
        <PluginExplorer
          onClose={() => {
            setExploring(false);
            look();
          }}
          onPaused={() =>
            void reopened()
              .catch(() => undefined)
              .finally(look)
          }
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
          has={card.replaces ? rows.find((one) => one.id === card.id)?.granted : undefined}
          onClose={() => {
            setCard(null);
            void pluginForget().catch(() => {});
          }}
          onInstalled={(name) => {
            setCard(null);
            const said = card.replaces
              ? fill("pluginUpdated", name, card.version)
              : fill("pluginInstalled", name);
            doing(OTHERS, reopened(), said);
          }}
        />
      )}
      {refused && (
        <Modal
          title={t(refused.keeps ? "pluginUpdateRefusedTitle" : "pluginRefusedTitle")}
          onClose={() => setRefused(null)}
        >
          <p className="text-[13px] leading-relaxed">{refusedAs(refused.code, refused.about)}</p>
          {refused.keeps && (
            <p className="mt-2 text-[13px] leading-relaxed text-soft">
              {fill("pluginUpdateKeeps", refused.keeps)}
            </p>
          )}
          <div className="mt-5 flex justify-end">
            <button type="button" onClick={() => setRefused(null)} className={strong}>
              {t("close")}
            </button>
          </div>
        </Modal>
      )}

      {listed?.safe && (
        <div role="status" className="my-4">
          <Note
            kind="warn"
            title={t("pluginsSafe")}
            act={
              <NoteButton
                label={t("pluginsResume")}
                onPress={() => resume(t("pluginsResumed"))}
                disabled={working}
              />
            }
          >
            {listed.safe.suspect
              ? fill("pluginsSafeSuspect", listed.safe.suspect)
              : t("pluginsSafeWhy")}
          </Note>
        </div>
      )}
      <SettingsBand row="pluginsOfficial" which="plugins">
        <PluginRows rows={officials.filter((row) => !row.hidden)} {...each} />
        <Hidden
          all={[...officials.filter((row) => row.hidden), ...away]}
          working={working}
          onShow={show}
        />
      </SettingsBand>

      {(COMMUNITY_PLUGINS || others.length > 0) && (
        <section data-community>
          <Band
            label={t("pluginsOthers")}
            tag={
              others.length > 0 &&
              fill("pluginsCount", String(others.length), String(others.filter(running).length))
            }
          />
          {COMMUNITY_PLUGINS && (
            <>
              <div className="border-t border-hair">
                <Line
                  row="pluginsCommunity"
                  why={t(community ? "pluginsCommunityWhy" : "pluginsCommunityOff")}
                  which="pluginsCommunity"
                >
                  <Knob
                    on={community}
                    label={t("pluginsCommunity")}
                    disabled={!listed || working}
                    onPress={() => doing("pluginsCommunity", allow(!community))}
                  />
                </Line>
              </div>
              {community && (
                <Adding
                  disabled={working}
                  onExplore={() => setExploring(true)}
                  onInstall={(from) => void install(from)}
                />
              )}
            </>
          )}
          {listed && community && others.length === 0 && (
            <p className="mt-3 ml-1 text-[12.5px] text-faint">{t("pluginsNone")}</p>
          )}
          <div className="mt-3">
            <PluginsFolded rows={others} still={!community} {...each} />
          </div>
        </section>
      )}
      <MermaidPicker
        plugins={opened}
        working={working}
        onPick={(id) => doing("plugins", pluginDrawsMermaid(id).then(reopened))}
      />
    </div>
  );
}

interface HiddenProps {
  readonly all: readonly (Row | Away)[];
  readonly working: boolean;
  readonly onShow: (one: Row | Away) => void;
}

// One the person removed before hiding was there comes back the same way.
function Hidden({ all, working, onShow }: HiddenProps) {
  if (all.length === 0) return null;
  return (
    <p className="mt-2.5 ml-1 flex flex-wrap gap-x-3 text-[12.5px] text-faint">
      {t("pluginsHidden")}
      {all.map((one) => (
        <span key={one.id} data-away={one.id}>
          {one.name}{" "}
          <button
            type="button"
            aria-label={fill("pluginShowNamed", one.name)}
            onClick={() => onShow(one)}
            disabled={working}
            className="rounded-md text-accent hover:underline disabled:text-faint disabled:no-underline"
          >
            {t("pluginShow")}
          </button>
        </span>
      ))}
    </p>
  );
}

interface AddingProps {
  readonly disabled: boolean;
  readonly onExplore: () => void;
  readonly onInstall: (from: "folder" | "zip") => void;
}

function Adding({ disabled, onExplore, onInstall }: AddingProps) {
  return (
    <div data-adding="" className="mt-3">
      <div className="flex flex-wrap items-center gap-2">
        <button
          type="button"
          onClick={onExplore}
          disabled={disabled}
          title={t("pluginsExploreWhy")}
          className={strong}
        >
          {t("pluginsExplore")}
        </button>
        <button type="button" onClick={() => onInstall("zip")} disabled={disabled} className={mild}>
          {t("pluginsInstallZip")}
        </button>
        <span className="ml-1 text-[12.5px] text-faint">
          {t("pluginsMaking")}{" "}
          <button
            type="button"
            onClick={() => onInstall("folder")}
            disabled={disabled}
            title={t("pluginsInstallWhy")}
            className="rounded-md text-accent hover:underline disabled:text-faint disabled:no-underline"
          >
            {t("pluginsInstall")}
          </button>
        </span>
      </div>
      <Feedback which="pluginsAdd" />
    </div>
  );
}
