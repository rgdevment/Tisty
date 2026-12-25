import { useEffect, useRef, useState } from "react";
import {
  type Card,
  directoryAbout,
  directoryInstall,
  directoryOpen,
  directoryRefresh,
  pluginLookOwn,
  type Shelf,
  type Shelved,
} from "../api/pluginKeeping";
import { fill, t, type Word } from "../locales";
import { CLASS_WORD, canOf, refusedAs, troubleOf } from "../plugins/keeping";
import { filedUnder, NOTHING_SOUGHT, shelvedFor } from "../plugins/sifting";
import { dateSaid, stamp } from "../spreadDays";
import Modal from "./Modal";
import PluginMark from "./PluginMark";
import PluginSift from "./PluginSift";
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
  unpublished: "pluginsUnpublished",
};

const TONE: Record<Shelved["permissions"][number]["class"], string> = {
  minimal: "text-faint",
  medium: "text-soft",
  risky: "text-hue-amber",
  critical: "text-urgent",
};

export default function PluginExplorer({ onClose, onCard, onPaused }: Props) {
  const [shelf, setShelf] = useState<Shelf | null>(null);
  const [sought, setSought] = useState(NOTHING_SOUGHT);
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
    (entry.carried ? pluginLookOwn : directoryInstall)(entry.id)
      .then((looked) =>
        looked.kind === "card" ? onCard(looked) : setTrouble(refusedAs(looked.code, looked.about)),
      )
      .catch((problem) => setTrouble(troubleOf(problem)))
      .finally(() => setBusy(false));
  };

  const said = refreshed ?? (shelf && STANDING[shelf.standing]);
  const found = shelf ? shelvedFor(shelf.entries, sought) : [];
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
          onKeyword={(keyword) => {
            setChosen(null);
            setTrouble(undefined);
            setSought({ ...NOTHING_SOUGHT, asked: keyword });
          }}
          trouble={trouble}
        />
      ) : (
        <>
          <div className="flex items-center gap-2">
            <input
              {...searchField}
              ref={search}
              type="search"
              value={sought.asked}
              onChange={(event) => setSought({ ...sought, asked: event.target.value })}
              placeholder={t("explorerSearch")}
              aria-label={t("explorerSearch")}
              disabled={!shelf?.entries.length}
              className={`min-w-0 flex-1 rounded-[10px] border border-line bg-bg px-3 py-1.5 text-[13px] ${off}`}
            />
            {shelf?.standing === "ready" && shelf.entries.length > 0 && (
              <PluginSift
                sought={sought}
                onSought={setSought}
                filed={filedUnder(shelf.entries)}
                orders
              />
            )}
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
          {(sought.asked.trim() || sought.category) && found.length === 0 && (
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

interface KeywordsProps {
  all: string[];
  onKeyword: (keyword: string) => void;
}

function Keywords({ all, onKeyword }: KeywordsProps) {
  if (all.length === 0) return null;
  return (
    <span className="mt-2.5 flex flex-wrap gap-1">
      {all.map((one) => (
        <button
          key={one}
          type="button"
          aria-label={fill("explorerFindKeyword", one)}
          onClick={() => onKeyword(one)}
          className="rounded-full bg-hover px-2 py-px text-[10.5px] text-soft hover:text-ink"
        >
          {one}
        </button>
      ))}
    </span>
  );
}

// Its author's own words, so they are only ever text.
function About({ id }: { id: string }) {
  const [said, setSaid] = useState<string | null>(null);
  useEffect(() => {
    let gone = false;
    directoryAbout(id)
      .then((about) => gone || setSaid(about))
      .catch(() => {});
    return () => {
      gone = true;
    };
  }, [id]);
  if (!said) return null;
  return (
    <p
      data-about=""
      className="mt-2 whitespace-pre-line text-[12.5px] leading-relaxed text-soft [overflow-wrap:anywhere]"
    >
      {said}
    </p>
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
  onKeyword: (keyword: string) => void;
  trouble?: string;
}

function Chosen({ entry, busy, onBack, onInstall, onKeyword, trouble }: ChosenProps) {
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
        {[
          fill("pluginBy", entry.author),
          fill("pluginVersion", entry.version),
          ...(entry.on ? [dateSaid(entry.on, stamp(new Date()))] : []),
          entry.id,
        ].join(" · ")}
      </p>
      {entry.description && <p className="mt-2 text-[13px] leading-relaxed">{entry.description}</p>}
      <About id={entry.id} />
      <Keywords all={entry.keywords} onKeyword={onKeyword} />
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
            <span className="mt-auto pt-1 text-[11.5px] text-faint">
              {fill("pluginBy", entry.author)}
            </span>
          </button>
        </li>
      ))}
    </ul>
  );
}
