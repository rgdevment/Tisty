import { useEffect, useRef, useState } from "react";
import {
  type Card,
  directoryInstall,
  directoryOpen,
  directoryRefresh,
  pluginLookOwn,
  type Shelf,
  type Shelved,
} from "../api/pluginKeeping";
import { fill, t, type Word } from "../locales";
import { CLASS_WORD, canOf, matching, refusedAs, troubleOf } from "../plugins/keeping";
import Modal from "./Modal";
import PluginMark from "./PluginMark";
import { Note } from "./RowNotes";
import { mild, off, strong } from "./Rows";
import { searchField } from "./searchField";

interface Props {
  onClose: () => void;
  onCard: (card: Card) => void;
  onPaused: () => void;
}

const STANDING: Partial<Record<Shelf["standing"], Word>> = {
  empty: "explorerEmpty",
  noDirectory: "explorerNoDirectory",
};

const REFRESHED: Partial<Record<Shelf["standing"], Word>> = {
  ready: "explorerRefreshed",
  noDirectory: "explorerStillNoDirectory",
};

const TONE: Record<Shelved["permissions"][number]["class"], string> = {
  minimal: "text-faint",
  medium: "text-soft",
  risky: "text-hue-amber",
  critical: "text-urgent",
};

export default function PluginExplorer({ onClose, onCard, onPaused }: Props) {
  const [shelf, setShelf] = useState<Shelf | null>(null);
  const [asked, setAsked] = useState("");
  const [chosen, setChosen] = useState<Shelved | null>(null);
  const [busy, setBusy] = useState(false);
  const [trouble, setTrouble] = useState<string>();
  const [refreshed, setRefreshed] = useState<Word>();

  useEffect(() => {
    directoryOpen()
      .then(setShelf)
      .catch((problem) => setTrouble(troubleOf(problem)));
  }, []);

  const search = useRef<HTMLInputElement>(null);
  const renew = useRef<HTMLButtonElement>(null);
  const standing = shelf?.standing;
  useEffect(() => {
    if (standing && !chosen) (standing === "ready" ? search : renew).current?.focus();
  }, [standing, chosen]);

  const refresh = () => {
    setBusy(true);
    setTrouble(undefined);
    setRefreshed(undefined);
    directoryRefresh()
      .then((next) => {
        setShelf(next);
        setRefreshed(REFRESHED[next.standing]);
        if (next.paused?.length) onPaused();
      })
      .catch((problem) => setTrouble(troubleOf(problem)))
      .finally(() => setBusy(false));
  };

  const install = (entry: Shelved) => {
    setBusy(true);
    setTrouble(undefined);
    (entry.official ? pluginLookOwn : directoryInstall)(entry.id)
      .then((looked) =>
        looked.kind === "card" ? onCard(looked) : setTrouble(refusedAs(looked.code, looked.about)),
      )
      .catch((problem) => setTrouble(troubleOf(problem)))
      .finally(() => setBusy(false));
  };

  const said = refreshed ?? (shelf && STANDING[shelf.standing]);
  const found = shelf ? matching(shelf.entries, asked) : [];
  return (
    <Modal title={t("pluginsExplore")} wide="page" onClose={onClose} closable>
      {chosen ? (
        <Chosen
          entry={chosen}
          busy={busy}
          onBack={() => {
            setChosen(null);
            setTrouble(undefined);
          }}
          onInstall={install}
          trouble={trouble}
        />
      ) : (
        <>
          <div className="flex items-center gap-2">
            <input
              {...searchField}
              ref={search}
              type="search"
              value={asked}
              onChange={(event) => setAsked(event.target.value)}
              placeholder={t("explorerSearch")}
              aria-label={t("explorerSearch")}
              disabled={!shelf?.entries.length}
              className={`min-w-0 flex-1 rounded-[10px] border border-line bg-bg px-3 py-1.5 text-[13px] ${off}`}
            />
            <button
              ref={renew}
              type="button"
              onClick={refresh}
              disabled={busy}
              className={standing === "ready" ? mild : strong}
            >
              {t("explorerRefresh")}
            </button>
          </div>
          <p role="status" className="mt-4 text-[13px] text-faint empty:hidden">
            {said && t(said)}
          </p>
          {shelf?.paused?.length ? (
            <div role="alert" className="mt-4">
              <Note kind="warn" title={fill("explorerPaused", shelf.paused.join(" · "))}>
                {t("explorerPausedWhy")}
              </Note>
            </div>
          ) : null}
          {asked.trim() && found.length === 0 && (
            <p className="mt-4 text-[13px] text-faint">{t("explorerNone")}</p>
          )}
          <Entries entries={found} onChoose={setChosen} />
          {shelf && !shelf.community && shelf.standing === "ready" && (
            <p className="mt-4 text-[12.5px] text-faint">{t("explorerCommunityOff")}</p>
          )}
        </>
      )}
      {!chosen && <Trouble said={trouble} />}
    </Modal>
  );
}

function Trouble({ said }: { said?: string }) {
  if (!said) return null;
  return (
    <p role="alert" className="mt-3 text-[12.5px] text-urgent [overflow-wrap:anywhere]">
      {said}
    </p>
  );
}

function Tags({ tags }: { tags: string[] }) {
  if (tags.length === 0) return null;
  return (
    <span className="mt-1.5 flex flex-wrap gap-1">
      {tags.map((tag) => (
        <span key={tag} className="rounded-full bg-hover px-2 py-px text-[10.5px] text-soft">
          {tag}
        </span>
      ))}
    </span>
  );
}

function Newest({ entry, newest }: { entry: Shelved; newest: NonNullable<Shelved["newest"]> }) {
  const withdrawn = newest.code === "withdrawn";
  const title = withdrawn ? "explorerNewerWithdrawn" : "explorerNewer";
  return (
    <div className="mt-3">
      <Note
        kind={withdrawn ? "warn" : "na"}
        title={entry.opens ? fill(title, newest.version) : t("explorerNoneRuns")}
      >
        {withdrawn ? t("explorerNewerBefore") : refusedAs(newest.code, newest.about)}
      </Note>
    </div>
  );
}

interface ChosenProps {
  entry: Shelved;
  busy: boolean;
  onBack: () => void;
  onInstall: (entry: Shelved) => void;
  trouble?: string;
}

function Chosen({ entry, busy, onBack, onInstall, trouble }: ChosenProps) {
  const back = useRef<HTMLButtonElement>(null);
  useEffect(() => back.current?.focus(), []);
  return (
    <div>
      <button
        ref={back}
        type="button"
        onClick={onBack}
        className="rounded-md text-[12.5px] text-accent hover:underline"
      >
        ← {t("explorerBack")}
      </button>
      <div className="mt-3 flex items-center gap-2">
        <h3 className="text-[13px] font-semibold">{entry.name}</h3>
        {entry.official && <PluginMark official from="reviewedToChangeTisty" />}
      </div>
      <p className="text-[12.5px] text-faint">
        {fill("pluginVersion", entry.version)} · {entry.id}
      </p>
      {entry.description && <p className="mt-2 text-[13px] leading-relaxed">{entry.description}</p>}
      <Tags tags={entry.tags} />
      {entry.another !== null && (
        <div className="mt-4">
          <Note kind="warn" title={t("explorerAnother")}>
            {refusedAs("anotherHere", entry.another)}
          </Note>
        </div>
      )}
      {entry.installed === null && entry.newest && <Newest entry={entry} newest={entry.newest} />}
      {entry.permissions.length > 0 && (
        <>
          <h4 className="mt-4 text-[12.5px] font-semibold text-soft">{t("explorerAsks")}</h4>
          <ul>
            {entry.permissions.map((one) => (
              <li
                key={`${one.id} ${one.required}`}
                className="flex items-center gap-3 border-b border-hair py-1.5 text-[13px]"
              >
                <span className="min-w-0 flex-1">{canOf(one.id)}</span>
                <span className={`text-[11.5px] font-medium ${TONE[one.class]}`}>
                  {t(CLASS_WORD[one.class])}
                </span>
                {one.required && (
                  <span className="text-[11.5px] text-faint">{t("pluginRequired")}</span>
                )}
              </li>
            ))}
          </ul>
        </>
      )}
      <p className="mt-3 text-[11.5px] text-faint">{t("explorerAsksNote")}</p>
      <Trouble said={trouble} />
      <div className="mt-4 flex justify-end">
        <button
          type="button"
          onClick={() => onInstall(entry)}
          disabled={busy || entry.installed !== null || entry.another !== null || !entry.opens}
          className={strong}
        >
          {entry.installed === null
            ? t("pluginInstallGo")
            : fill("explorerInstalledAt", entry.installed)}
        </button>
      </div>
    </div>
  );
}

interface EntriesProps {
  entries: Shelved[];
  onChoose: (entry: Shelved) => void;
}

function Entries({ entries, onChoose }: EntriesProps) {
  if (entries.length === 0) return null;
  return (
    <ul className="mt-4 grid gap-2 sm:grid-cols-2">
      {entries.map((entry) => (
        <li key={entry.id}>
          <button
            type="button"
            data-entry={entry.id}
            onClick={() => onChoose(entry)}
            className="flex h-full w-full flex-col rounded-[10px] border border-hair px-3 py-2.5 text-left hover:bg-hover"
          >
            <span className="flex items-baseline gap-2">
              <span className="min-w-0 truncate text-[13px] font-semibold">{entry.name}</span>
              {entry.official && <PluginMark official from="reviewedToChangeTisty" />}
              {entry.installed !== null ? (
                <span className="ml-auto shrink-0 text-[11.5px] text-faint">
                  {fill("explorerInstalledAt", entry.installed)}
                </span>
              ) : (
                entry.opens &&
                entry.another === null && (
                  <span className="ml-auto shrink-0 text-[12.5px] font-medium text-accent">
                    {t("pluginInstallGo")}
                  </span>
                )
              )}
            </span>
            {entry.description && (
              <span className="mt-0.5 line-clamp-2 block text-[12.5px] text-soft">
                {entry.description}
              </span>
            )}
            <Tags tags={entry.tags} />
          </button>
        </li>
      ))}
    </ul>
  );
}
