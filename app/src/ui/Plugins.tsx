import { open } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useState } from "react";
import { onTold } from "../api/events";
import {
  type Ahead,
  type Away,
  directoryInstall,
  directoryRefresh,
  type Looked as Judged,
  type Listed,
  type Card as Looked,
  type PausedUpdate,
  type Places,
  pluginConfigure,
  pluginDrawsMermaid,
  pluginForget,
  pluginLook,
  pluginLookOwn,
  pluginPlaces,
  pluginRemove,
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
import { fill, locale, t } from "../locales";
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
import { PluginsSifted } from "./PluginRows";
import { Feedback, Note, NoteButton } from "./RowNotes";
import { Knob, Line, mild, strong } from "./Rows";
import SettingsBand from "./SettingsBand";

interface Props {
  tell: (word?: Word) => void;
  fail: (word?: Word) => void;
}

type PluginCard = "plugins" | "pluginsAdd" | "pluginsCommunity";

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
  const [renewing, setRenewing] = useState(false);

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
    return done("plugins", updated(looked, NOTHING_NEW), said);
  };

  const looking = (look: Promise<Judged>, keeps?: string) => {
    setWorking(true);
    look
      .then((looked) => taken(looked, keeps))
      .catch((problem) => fail({ card: "plugins", text: troubleOf(problem) }))
      .finally(() => setWorking(false));
  };
  const update = (row: Row) => {
    if (paused.some((one) => one.id === row.id)) return looking(pluginLookOwn(row.id), row.version);
    setBringing(row.id);
    looking(
      directoryInstall(row.id).finally(() => setBringing(null)),
      row.version,
    );
  };

  // The only time this page asks the network without a plugin named: when the person presses it.
  const renew = () => {
    setWorking(true);
    setRenewing(true);
    directoryRefresh()
      .then(async (shelf) => {
        if (shelf.paused?.length) await reopened();
        const newer = (await pluginsAhead()) ?? [];
        const names = rows.filter((row) => newer.some((one) => one.id === row.id));
        const said = names.length
          ? fill("pluginsNewer", names.map((row) => row.name).join(" · "))
          : t(shelf.standing === "ready" ? "pluginsUpToDate" : "pluginsUnpublished");
        const stopped = shelf.paused?.length && fill("explorerPaused", shelf.paused.join(" · "));
        tell({ card: "pluginsAdd", text: stopped ? `${said} ${stopped}` : said });
      })
      .catch((problem) => fail({ card: "pluginsAdd", text: troubleOf(problem) }))
      .finally(() => {
        setWorking(false);
        setRenewing(false);
        look();
      });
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
    doing("plugins", on ? start() : stop(row.id));
  };
  const remove = async (row: Row) => {
    const said = fill("pluginRemoveSure", row.name);
    const back = row.official ? `${said} ${t("pluginRemoveBack")}` : said;
    if (!(await sure(back, { yes: t("pluginRemove"), no: t("cancel") }))) return;
    letGo(row.id);
    doing("plugins", pluginRemove(row.id).then(reopened), fill("pluginRemoved", row.name));
  };

  const community = listed?.community ?? false;
  const rows = (listed?.plugins ?? [])
    .map(spoken)
    .sort((one, other) => one.name.localeCompare(other.name, locale()));
  const running = (row: Row) =>
    (community || row.official) && isOn(row, paused.find((one) => one.id === row.id) ?? null);
  const replaced = card?.replaces ? rows.find((one) => one.id === card.id) : undefined;
  const each = {
    paused,
    ahead,
    bringing,
    working,
    community,
    onTurn: turn,
    onConfigure: configure,
    onRemove: (row: Row) => void remove(row),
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
          has={replaced?.granted}
          over={replaced?.name}
          waits={paused.some((one) => one.id === card.id)}
          onClose={() => {
            setCard(null);
            void pluginForget().catch(() => {});
          }}
          onInstalled={(name) => {
            setCard(null);
            const said = card.replaces
              ? fill("pluginUpdated", name, card.version)
              : fill("pluginInstalled", name);
            doing("plugins", reopened(), said);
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
      {COMMUNITY_PLUGINS && (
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
      )}
      {COMMUNITY_PLUGINS && listed && (
        <Adding
          community={community}
          disabled={working}
          onExplore={() => setExploring(true)}
          onInstall={(from) => void install(from)}
        />
      )}
      {!COMMUNITY_PLUGINS && listed && (
        <Renewing disabled={working} busy={renewing} onRenew={renew} />
      )}
      <SettingsBand
        row="pluginsInstalled"
        which="plugins"
        tag={
          rows.length > 0 &&
          fill("pluginsCount", String(rows.filter(running).length), String(rows.length))
        }
      >
        {listed && rows.length === 0 && (
          <p className="ml-1 text-[12.5px] text-faint">{t("pluginsNone")}</p>
        )}
        <PluginsSifted rows={rows} {...each} />
        <Missing all={away} working={working} onInstall={(one) => looking(pluginLookOwn(one.id))} />
      </SettingsBand>
      <MermaidPicker
        plugins={opened}
        working={working}
        onPick={(id) => doing("plugins", pluginDrawsMermaid(id).then(reopened))}
      />
    </div>
  );
}

interface MissingProps {
  readonly all: readonly Away[];
  readonly working: boolean;
  readonly onInstall: (one: Away) => void;
}

// One of Tisty's own needs neither the community's nor a directory: it is brought back from here.
function Missing({ all, working, onInstall }: MissingProps) {
  if (all.length === 0) return null;
  return (
    <p className="mt-2.5 ml-1 flex flex-wrap gap-x-3 text-[12.5px] text-faint">
      {t("pluginsMissing")}
      {all.map((one) => (
        <span key={one.id} data-away={one.id}>
          {one.name}{" "}
          <button
            type="button"
            aria-label={fill("pluginInstallTitle", one.name)}
            onClick={() => onInstall(one)}
            disabled={working}
            className="rounded-md text-accent hover:underline disabled:text-faint disabled:no-underline"
          >
            {t("pluginInstallGo")}
          </button>
        </span>
      ))}
    </p>
  );
}

interface RenewingProps {
  readonly disabled: boolean;
  readonly busy: boolean;
  readonly onRenew: () => void;
}

// Where the community is closed there is nothing to explore: only newer versions of Tisty's own to look for.
function Renewing({ disabled, busy, onRenew }: RenewingProps) {
  return (
    <div data-renewing="" className="mt-3">
      <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
        <button
          type="button"
          onClick={onRenew}
          disabled={disabled}
          aria-busy={busy}
          className={mild}
        >
          {t(busy ? "lookingNow" : "pluginsRenew")}
        </button>
        <span className="text-[12.5px] text-faint">{t("pluginsRenewWhy")}</span>
      </div>
      <Feedback which="pluginsAdd" />
    </div>
  );
}

interface AddingProps {
  /** While it is off only Tisty's own are there to explore, and nothing is installed from a file. */
  readonly community: boolean;
  readonly disabled: boolean;
  readonly onExplore: () => void;
  readonly onInstall: (from: "folder" | "zip") => void;
}

function Adding({ community, disabled, onExplore, onInstall }: AddingProps) {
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
        {community && (
          <>
            <button
              type="button"
              onClick={() => onInstall("zip")}
              disabled={disabled}
              className={mild}
            >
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
          </>
        )}
      </div>
      <Feedback which="pluginsAdd" />
    </div>
  );
}
