import { useEffect, useState } from "react";
import {
  type Card,
  directoryInstall,
  directoryOpen,
  directoryRefresh,
  type Shelf,
  type Shelved,
} from "../api/pluginKeeping";
import { fill, t, type Word } from "../locales";
import { CLASS_WORD, canOf, matching, refusedAs, troubleOf } from "../plugins/keeping";
import Modal from "./Modal";
import { mild, strong } from "./Rows";

interface Props {
  onClose: () => void;
  onCard: (card: Card) => void;
}

const STANDING: Partial<Record<Shelf["standing"], Word>> = {
  empty: "explorerEmpty",
  noDirectory: "explorerNoDirectory",
};

const TONE: Record<Shelved["permissions"][number]["class"], string> = {
  minimal: "text-faint",
  medium: "text-soft",
  risky: "text-hue-amber",
  critical: "text-urgent",
};

export default function PluginExplorer({ onClose, onCard }: Props) {
  const [shelf, setShelf] = useState<Shelf | null>(null);
  const [asked, setAsked] = useState("");
  const [chosen, setChosen] = useState<Shelved | null>(null);
  const [busy, setBusy] = useState(false);
  const [trouble, setTrouble] = useState<string>();

  useEffect(() => {
    directoryOpen()
      .then(setShelf)
      .catch((problem) => setTrouble(troubleOf(problem)));
  }, []);

  const refresh = () => {
    setBusy(true);
    setTrouble(undefined);
    directoryRefresh()
      .then(setShelf)
      .catch((problem) => setTrouble(troubleOf(problem)))
      .finally(() => setBusy(false));
  };

  const install = (entry: Shelved) => {
    setBusy(true);
    setTrouble(undefined);
    directoryInstall(entry.id)
      .then((looked) =>
        looked.kind === "card" ? onCard(looked) : setTrouble(refusedAs(looked.code, looked.about)),
      )
      .catch((problem) => setTrouble(troubleOf(problem)))
      .finally(() => setBusy(false));
  };

  const said = shelf && STANDING[shelf.standing];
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
        />
      ) : (
        <>
          <div className="flex items-center gap-2">
            <input
              type="search"
              value={asked}
              onChange={(event) => setAsked(event.target.value)}
              placeholder={t("explorerSearch")}
              aria-label={t("explorerSearch")}
              disabled={shelf?.standing !== "ready"}
              className="min-w-0 flex-1 rounded-[10px] border border-line bg-bg px-3 py-1.5 text-[13px]"
            />
            <button
              type="button"
              onClick={refresh}
              disabled={busy || shelf?.standing === "noDirectory"}
              className={mild}
            >
              {t("explorerRefresh")}
            </button>
          </div>
          {said && <p className="mt-4 text-[13px] text-faint">{t(said)}</p>}
          {shelf?.standing === "ready" && found.length === 0 && (
            <p className="mt-4 text-[13px] text-faint">{t("explorerNone")}</p>
          )}
          <Section
            title={t("explorerOfficial")}
            entries={found.filter((entry) => entry.official)}
            onChoose={setChosen}
          />
          <Section
            title={t("explorerCommunity")}
            entries={found.filter((entry) => !entry.official)}
            onChoose={setChosen}
          />
          {shelf && !shelf.community && shelf.standing === "ready" && (
            <p className="mt-4 text-[12.5px] text-faint">{t("explorerCommunityOff")}</p>
          )}
        </>
      )}
      {trouble && (
        <p role="alert" className="mt-3 text-[12.5px] text-urgent [overflow-wrap:anywhere]">
          {trouble}
        </p>
      )}
    </Modal>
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

interface ChosenProps {
  entry: Shelved;
  busy: boolean;
  onBack: () => void;
  onInstall: (entry: Shelved) => void;
}

function Chosen({ entry, busy, onBack, onInstall }: ChosenProps) {
  return (
    <div>
      <button type="button" onClick={onBack} className="text-[12.5px] text-accent hover:underline">
        ← {t("explorerBack")}
      </button>
      <h3 className="mt-3 text-[13px] font-semibold">{entry.name}</h3>
      <p className="text-[12.5px] text-faint">
        {fill("pluginVersion", entry.version)} · {entry.id}
      </p>
      {entry.description && <p className="mt-2 text-[13px] leading-relaxed">{entry.description}</p>}
      <Tags tags={entry.tags} />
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
                {one.required && (
                  <span className="text-[11.5px] text-faint">{t("pluginRequired")}</span>
                )}
                <span className={`text-[11.5px] font-medium ${TONE[one.class]}`}>
                  {t(CLASS_WORD[one.class])}
                </span>
              </li>
            ))}
          </ul>
        </>
      )}
      <p className="mt-3 text-[11.5px] text-faint">{t("explorerAsksNote")}</p>
      <div className="mt-4 flex justify-end">
        <button
          type="button"
          onClick={() => onInstall(entry)}
          disabled={busy || entry.installed !== null}
          className={strong}
        >
          {entry.installed === null
            ? t("explorerInstall")
            : fill("explorerInstalledAt", entry.installed)}
        </button>
      </div>
    </div>
  );
}

interface SectionProps {
  title: string;
  entries: Shelved[];
  onChoose: (entry: Shelved) => void;
}

function Section({ title, entries, onChoose }: SectionProps) {
  if (entries.length === 0) return null;
  return (
    <section className="mt-4">
      <h3 className="text-[12.5px] font-semibold text-soft">{title}</h3>
      <ul className="mt-2 grid gap-2 sm:grid-cols-2">
        {entries.map((entry) => (
          <li key={entry.id}>
            <button
              type="button"
              data-entry={entry.id}
              onClick={() => onChoose(entry)}
              className="flex h-full w-full flex-col rounded-[10px] border border-hair px-3 py-2.5 text-left hover:bg-hover"
            >
              <span className="flex items-baseline gap-2">
                <span className="min-w-0 flex-1 truncate text-[13px] font-semibold">
                  {entry.name}
                </span>
                {entry.installed !== null && (
                  <span className="shrink-0 text-[11.5px] text-faint">
                    {fill("explorerInstalledAt", entry.installed)}
                  </span>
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
    </section>
  );
}
