import { getCurrentWindow } from "@tauri-apps/api/window";
import { useCallback, useEffect, useRef, useState } from "react";
import { onTold } from "../api/events";
import {
  type Asked,
  type Card,
  type Kept,
  type Places,
  pluginForget,
  pluginGrant,
  pluginKept,
  pluginLookOwn,
  pluginPlaces,
  pluginRemove,
  pluginTurnOn,
} from "../api/pluginKeeping";
import { pluginsResume } from "../api/pluginStart";
import { pluginLinkedWithdraw } from "../api/plugins";
import { fill, t } from "../locales";
import { leftUnsaved } from "../saving";
import { sure } from "../sure";
import PluginApproved from "../ui/PluginApproved";
import PluginElsewhere from "../ui/PluginElsewhere";
import PluginInstall from "../ui/PluginInstall";
import PluginPermissions, { Allowing, type Pointed } from "../ui/PluginPermissions";
import PluginSettings from "../ui/PluginSettings";
import PluginStanding, { standsWell } from "../ui/PluginStanding";
import PluginSystem from "../ui/PluginSystem";
import { mild, risky, strong } from "../ui/Rows";
import TitleBar from "../ui/viewer/TitleBar";
import WindowChrome from "../ui/WindowChrome";
import { Zone } from "../ui/Zone";
import { spokenAs } from "./host";
import {
  FROM_WORD,
  leftOutNow,
  refusedAs,
  stoppedNow,
  troubleOf,
  turnedOffNow,
  warningFor,
  withdrawnNow,
} from "./keeping";

interface Note {
  readonly text: string;
  readonly bad: boolean;
}

interface Props {
  readonly id: string;
  readonly permission?: string | null;
}

export default function PluginWindow({ id, permission }: Props) {
  const [kept, setKept] = useState<Kept | null>(null);
  const [places, setPlaces] = useState<Places | null>(null);
  const [answering, setAnswering] = useState<Card | null>(null);
  const [allowing, setAllowing] = useState<Asked | null>(null);
  const [note, setNote] = useState<Note | null>(null);
  const [working, setWorking] = useState(false);
  const [pointed, setPointed] = useState<Pointed | null>(permission ? { permission } : null);

  const [settled, setSettled] = useState(false);
  const ready = useCallback(() => setSettled(true), []);

  const failed = useCallback(
    (problem: unknown) => setNote({ text: troubleOf(problem), bad: true }),
    [],
  );
  const looks = useRef(0);
  const look = useCallback(() => {
    looks.current += 1;
    const mine = looks.current;
    const last = () => mine === looks.current;
    pluginKept(id)
      .then((now) => last() && setKept(now))
      .catch((problem) => last() && failed(problem));
    pluginPlaces()
      .then(setPlaces)
      .catch(() => {});
  }, [id, failed]);
  useEffect(look, [look]);
  useEffect(() => {
    const heard = onTold("pluginsChanged", look);
    window.addEventListener("focus", look);
    return () => {
      window.removeEventListener("focus", look);
      void heard.then((off) => off()).catch(() => undefined);
    };
  }, [look]);

  // Closing is leaving the field too. Rust takes a setting only from a window still open, so the window waits for it.
  useEffect(() => {
    const closing = getCurrentWindow().onCloseRequested(async () => {
      (document.activeElement as HTMLElement | null)?.blur();
      await leftUnsaved();
    });
    return () => void closing.then((off) => off()).catch(() => undefined);
  }, []);

  useEffect(() => {
    const heard = onTold("pluginPermission", ({ payload }) =>
      setPointed(payload ? { permission: payload } : null),
    );
    return () => void heard.then((off) => off()).catch(() => undefined);
  }, []);

  const doing = (work: Promise<unknown>, said = t("settingsKept")) => {
    setWorking(true);
    void work
      .then(() => setNote({ text: said, bad: false }))
      .catch(failed)
      .finally(() => {
        setWorking(false);
        look();
      });
  };

  const opened = kept?.package ? spokenAs(kept.package) : null;
  const name = opened?.name ?? kept?.row.name ?? "";

  const turn = (asked: Asked, on: boolean) => {
    if (!on) setPointed(null);
    if (on && (warningFor(kept?.row.official ?? false, asked) || asked.chosen)) setAllowing(asked);
    else doing(pluginGrant(id, asked.key, on, false));
  };

  const answer = () => {
    setWorking(true);
    void pluginLookOwn(id)
      .then((looked) =>
        looked.kind === "card"
          ? setAnswering(looked)
          : setNote({ text: refusedAs(looked.code, looked.about), bad: true }),
      )
      .catch(failed)
      .finally(() => setWorking(false));
  };

  const remove = async () => {
    const said = fill("pluginRemoveSure", name);
    const back = kept?.row.official ? `${said} ${t("pluginRemoveBack")}` : said;
    if (await sure(back, { yes: t("pluginRemove"), no: t("cancel") }))
      doing(pluginRemove(id), fill("pluginRemoved", name));
  };

  return (
    <main className="tisty-own relative flex h-full flex-col bg-bg font-sans text-ink">
      <WindowChrome flush />
      <TitleBar title={name} under={t("pluginConfigureUnder")} />
      {kept && (
        <div data-plugin={id} className="scroller min-h-0 flex-1 overflow-y-auto px-4 py-3">
          <Header
            kept={kept}
            working={working}
            onAnswer={answer}
            onTurnOn={(leftOut) =>
              doing(leftOut ? pluginsResume() : pluginTurnOn(id), fill("pluginTurnedOn", name))
            }
          />
          <PluginSettings
            plugin={opened}
            places={places}
            working={working}
            onReady={ready}
            onSaved={() => setNote({ text: t("settingsKept"), bad: false })}
            onFailed={failed}
          />
          <PluginPermissions
            row={kept.row}
            places={places}
            working={working}
            pointed={settled ? pointed : null}
            onTurn={turn}
          />
          <PluginApproved
            id={id}
            kept={kept}
            working={working}
            onTake={(pattern) =>
              doing(pluginLinkedWithdraw(id, pattern), fill("pluginApprovedTaken", name))
            }
          />
          <PluginSystem id={id} from={kept} onFailed={failed} />
          <Zone>
            <div className="flex items-center gap-4 py-2.5">
              <span className="min-w-0 flex-1 text-[12.5px] leading-snug text-faint">
                {t("pluginRemoveWhy")}
              </span>
              <button
                type="button"
                onClick={() => void remove()}
                disabled={working}
                className={`shrink-0 ${risky}`}
              >
                {t("pluginRemove")}
              </button>
            </div>
          </Zone>
        </div>
      )}
      {note && (
        <p
          className={`m-0 shrink-0 px-4 py-1.5 text-[12.5px] ${note.bad ? "text-urgent" : "text-faint"}`}
          role={note.bad ? "alert" : "status"}
          data-note
        >
          {note.text}
        </p>
      )}
      {answering && (
        <PluginInstall
          card={answering}
          places={places}
          has={kept?.row.granted}
          waits={kept?.paused != null}
          onClose={() => {
            setAnswering(null);
            void pluginForget().catch(() => {});
          }}
          onInstalled={() => {
            setAnswering(null);
            setNote({ text: fill("pluginUpdated", name, answering.version), bad: false });
            look();
          }}
        />
      )}
      {allowing && kept && (
        <Allowing
          row={{ ...kept.row, name }}
          asked={allowing}
          places={places}
          onClose={() => setAllowing(null)}
          onAllow={(read, within) => {
            setAllowing(null);
            doing(pluginGrant(id, allowing.key, true, read, within));
          }}
        />
      )}
    </main>
  );
}

interface HeaderProps {
  readonly kept: Kept;
  readonly working: boolean;
  readonly onAnswer: () => void;
  readonly onTurnOn: (leftOut: boolean) => void;
}

function Header({ kept: { row, paused }, working, onAnswer, onTurnOn }: HeaderProps) {
  const leftOut = leftOutNow(row, paused);
  const well = standsWell(row, paused);
  return (
    <div className="flex items-start gap-3 pb-1.5">
      <span className="min-w-0 flex-1">
        <span className="block text-[12.5px] text-soft">
          {[
            fill("pluginVersion", row.version),
            ...(row.why === "unbacked" && !row.official
              ? []
              : [
                  t(row.official ? "pluginOfficial" : FROM_WORD[row.provenance]).replace(/\.$/, ""),
                ]),
            ...(well ? [t("pluginStandingReady")] : []),
          ].join(" · ")}
        </span>
        {!well && <PluginStanding row={row} paused={paused} />}
        <PluginElsewhere row={row} paused={paused} />
      </span>
      {paused && (
        <button type="button" onClick={onAnswer} disabled={working} className={strong}>
          {t("pluginPausedLook")}
        </button>
      )}
      {(stoppedNow(row, paused) || turnedOffNow(row, paused) || withdrawnNow(row) || leftOut) && (
        <button type="button" onClick={() => onTurnOn(leftOut)} disabled={working} className={mild}>
          {t("pluginTurnOn")}
        </button>
      )}
    </div>
  );
}
