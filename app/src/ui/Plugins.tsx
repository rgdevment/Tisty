import { open } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useState } from "react";
import {
  type Asked,
  type Away,
  type Listed,
  type Card as Looked,
  type PausedUpdate,
  type Places,
  pluginDrawsMermaid,
  pluginForget,
  pluginGrant,
  pluginLook,
  pluginPlaces,
  pluginRemove,
  pluginRestore,
  pluginsAway,
  pluginsCommunity,
  pluginsListed,
  pluginsPaused,
  pluginTurnOn,
  pluginUpdateApprove,
  type Row,
} from "../api/pluginKeeping";
import { pluginsResume } from "../api/pluginStart";
import { fill, t } from "../locales";
import { letGo, reopened } from "../plugins/health";
import { useHosted } from "../plugins/host";
import {
  canOf,
  FROM_WORD,
  mayLeave,
  mustPick,
  refusedAs,
  troubleOf,
  warningFor,
} from "../plugins/keeping";
import { withdraws } from "../plugins/linkedAsking";
import MermaidPicker from "../plugins/MermaidPicker";
import { sure } from "../sure";
import Card, { type Word } from "./Card";
import Modal from "./Modal";
import PluginApproved from "./PluginApproved";
import PluginAsked, { PluginMayLeave, PluginWarned } from "./PluginAsked";
import PluginExplorer from "./PluginExplorer";
import PluginInstall from "./PluginInstall";
import PluginPaused from "./PluginPaused";
import PluginSettings from "./PluginSettings";
import PluginSystem from "./PluginSystem";
import { Knob, mild, risky, strong } from "./Rows";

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
  const [answering, setAnswering] = useState<{ row: Row; update: PausedUpdate } | null>(null);
  const [places, setPlaces] = useState<Places | null>(null);
  const [card, setCard] = useState<Looked | null>(null);
  const [exploring, setExploring] = useState(false);
  const [refused, setRefused] = useState<Refusal | null>(null);
  const [allowing, setAllowing] = useState<{ row: Row; asked: Asked } | null>(null);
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

  const turnOn = (row: Row) =>
    doing("plugins", pluginTurnOn(row.id).then(reopened), fill("pluginTurnedOn", row.name));

  const resume = (said: string) => doing("plugins", pluginsResume().then(reopened), said);

  const remove = async (row: Row) => {
    if (!(await sure(fill("pluginRemoveSure", row.name)))) return;
    doing(
      "plugins",
      pluginRemove(row.id).then(() => letGo(row.id)),
      fill("pluginRemoved", row.name),
    );
  };

  // Turned off, their frames stop here and now; turned on, the ones installed open without a restart.
  const allow = async (on: boolean) => {
    const stopped = await pluginsCommunity(on);
    if (on) await reopened();
    else for (const id of stopped) letGo(id);
  };

  const turn = (row: Row, asked: Asked, on: boolean) => {
    if (on && (warningFor(row.official, asked) || asked.chosen)) {
      setAllowing({ row, asked });
      return;
    }
    doing("plugins", pluginGrant(row.id, asked.key, on, false).then(reopened));
  };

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
      {answering && (
        <PluginPaused
          update={answering.update}
          name={answering.row.name}
          has={answering.row.granted}
          places={places}
          onClose={() => setAnswering(null)}
          onAllow={(within) => {
            const { row, update } = answering;
            setAnswering(null);
            doing(
              "plugins",
              pluginUpdateApprove(row.id, update.print, within).then(reopened),
              fill("pluginPausedDone", row.name),
            );
          }}
        />
      )}
      {allowing && (
        <Allowing
          row={allowing.row}
          asked={allowing.asked}
          places={places}
          onClose={() => setAllowing(null)}
          onAllow={(read, within) => {
            setAllowing(null);
            doing(
              "plugins",
              pluginGrant(allowing.row.id, allowing.asked.key, true, read, within).then(reopened),
            );
          }}
        />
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
            <Plugin
              key={row.id}
              row={row}
              paused={paused.find((one) => one.id === row.id)}
              places={places}
              working={working}
              onTurn={(asked, on) => turn(row, asked, on)}
              onRemove={() => void remove(row)}
              onTurnOn={() => (row.failed ? resume(fill("pluginTurnedOn", row.name)) : turnOn(row))}
              onAnswer={(update) => setAnswering({ row, update })}
            >
              <PluginSettings
                plugin={opened.find((one) => one.id === row.id)}
                places={places}
                working={working}
                onSaved={() => tell({ card: "plugins", text: t("settingsKept") })}
                onFailed={(problem) => fail({ card: "plugins", text: troubleOf(problem) })}
              />
              <PluginApproved
                id={row.id}
                listed={listed}
                working={working}
                onTake={(pattern) =>
                  doing(
                    "plugins",
                    withdraws(row.id, pattern),
                    fill("pluginApprovedTaken", row.name),
                  )
                }
              />
              <PluginSystem
                id={row.id}
                listed={listed}
                onFailed={(problem) => fail({ card: "plugins", text: troubleOf(problem) })}
              />
            </Plugin>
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

interface PluginProps {
  row: Row;
  paused?: PausedUpdate;
  places: Places | null;
  working: boolean;
  onTurn: (asked: Asked, on: boolean) => void;
  onRemove: () => void;
  onTurnOn: () => void;
  onAnswer: (update: PausedUpdate) => void;
  children?: React.ReactNode;
}

function Plugin({
  row,
  paused,
  places,
  working,
  onTurn,
  onRemove,
  onTurnOn,
  onAnswer,
  children,
}: PluginProps) {
  // One kept out for another reason would stay out: only a plugin that could open is offered back.
  const stopped = row.stopped && row.standing === "ready" && !paused;
  // The community ones a failed start left out come back together, from the notice above.
  const leftOut = row.failed && row.official && row.standing === "ready" && !paused;
  return (
    <li data-plugin={row.id} className="mt-3 rounded-[10px] border border-hair px-3 py-2.5">
      <div className="flex items-start gap-3">
        <span className="min-w-0 flex-1">
          <span className="block text-[13px] font-semibold">
            {row.name}
            <span className="ml-2 text-[11.5px] font-normal text-faint">
              {fill("pluginVersion", row.version)}
              {row.official && ` · ${t("pluginOfficial")}`}
            </span>
          </span>
          {!row.official && (
            <span className="block text-[11.5px] text-faint">{t(FROM_WORD[row.provenance])}</span>
          )}
          {row.standing === "off" && (
            <span className="block text-[11.5px] text-hue-amber">{t("pluginStandingOff")}</span>
          )}
          {row.standing === "safe" && (
            <span className="block text-[11.5px] text-hue-amber">{t("pluginStandingSafe")}</span>
          )}
          {row.standing === "disabled" && row.why && !paused && (
            <span role="status" className="mt-1 block text-[11.5px] text-hue-amber">
              <span className="font-semibold">{t("pluginPaused")}</span> ·{" "}
              {refusedAs(row.why, row.about)}
            </span>
          )}
          {row.standing === "short" && !paused && (
            <span role="status" className="mt-1 block text-[11.5px] text-hue-amber">
              <span className="font-semibold">{t("pluginPaused")}</span> ·{" "}
              {fill(
                "pluginShortWhy",
                row.off
                  .filter((one) => one.required)
                  .map((one) => canOf(one.id))
                  .join(" · "),
              )}
            </span>
          )}
          {row.failed && (
            <span role="status" className="mt-1 block text-[11.5px] text-urgent">
              <span className="font-semibold">{t("pluginFailed")}</span> · {t("pluginFailedWhy")}
            </span>
          )}
          {paused && (
            <span role="status" className="mt-1 block text-[11.5px] text-hue-amber">
              <span className="font-semibold">{t("pluginPaused")}</span> ·{" "}
              {fill("pluginPausedWhy", paused.version)}
            </span>
          )}
          {stopped && (
            <span role="status" className="mt-1 block text-[11.5px] text-urgent">
              <span className="font-semibold">{t("pluginStopped")}</span> · {t("pluginStoppedWhy")}
            </span>
          )}
        </span>
        {paused && (
          <button
            type="button"
            onClick={() => onAnswer(paused)}
            disabled={working}
            className={mild}
          >
            {t("pluginPausedLook")}
          </button>
        )}
        {(stopped || leftOut) && (
          <button type="button" onClick={onTurnOn} disabled={working} className={mild}>
            {t("pluginTurnOn")}
          </button>
        )}
        <button type="button" onClick={onRemove} disabled={working} className={risky}>
          {t("pluginRemove")}
        </button>
      </div>
      <TurnedOff
        title={t("pluginAsksRequired")}
        all={row.off.filter((one) => one.required)}
        working={working}
        onTurn={onTurn}
      />
      {row.granted.length > 0 && (
        <>
          <h4 className="mt-2 text-[11.5px] font-semibold text-soft">{t("pluginGranted")}</h4>
          <ul>
            {row.granted.map((asked) => (
              <PluginAsked key={asked.key} asked={asked} places={places}>
                <Needed asked={asked} />
                <Knob
                  on
                  label={canOf(asked.id)}
                  disabled={working}
                  onPress={() => onTurn(asked, false)}
                />
              </PluginAsked>
            ))}
          </ul>
        </>
      )}
      <TurnedOff
        title={t("pluginOffered")}
        all={row.off.filter((one) => !one.required)}
        working={working}
        onTurn={onTurn}
      />
      {children}
    </li>
  );
}

interface TurnedOffProps {
  title: string;
  all: Asked[];
  working: boolean;
  onTurn: (asked: Asked, on: boolean) => void;
}

function TurnedOff({ title, all, working, onTurn }: TurnedOffProps) {
  if (all.length === 0) return null;
  return (
    <>
      <h4 className="mt-2 text-[11.5px] font-semibold text-soft">{title}</h4>
      <ul>
        {all.map((asked) => (
          <PluginAsked key={asked.key} asked={asked}>
            <Needed asked={asked} />
            <Knob
              on={false}
              label={canOf(asked.id)}
              disabled={working}
              onPress={() => onTurn(asked, true)}
            />
          </PluginAsked>
        ))}
      </ul>
    </>
  );
}

function Needed({ asked }: { asked: Asked }) {
  if (!asked.required) return null;
  return <span className="shrink-0 text-[11.5px] text-faint">{t("pluginRequired")}</span>;
}

interface AllowingProps {
  row: Row;
  asked: Asked;
  places: Places | null;
  onClose: () => void;
  onAllow: (read: boolean, within?: string) => void;
}

function Allowing({ row, asked, places, onClose, onAllow }: AllowingProps) {
  const warning = warningFor(row.official, asked);
  const [read, setRead] = useState(false);
  const [picked, setPicked] = useState<string>();
  const ready = (!warning || read) && (!mustPick(asked) || Boolean(picked));
  return (
    <Modal title={fill("pluginAllowTitle", canOf(asked.id))} onClose={onClose}>
      <p className="text-[12.5px] text-faint">{row.name}</p>
      <ul>
        <PluginAsked asked={asked} places={places} picked={picked} onPick={setPicked} />
      </ul>
      {mayLeave([...row.granted, asked]) && <PluginMayLeave />}
      {warning && <PluginWarned warning={warning} read={read} onRead={setRead} />}
      <div className="mt-5 flex justify-end gap-2">
        <button type="button" onClick={onClose} className={mild}>
          {t("cancel")}
        </button>
        <button
          type="button"
          onClick={() => onAllow(Boolean(warning) && read, picked)}
          disabled={!ready}
          className={strong}
        >
          {t("pluginAllow")}
        </button>
      </div>
    </Modal>
  );
}
