import { useState } from "react";
import {
  type Card,
  type DocumentType,
  type Places,
  pluginInstall,
  type Way,
} from "../api/pluginKeeping";
import { fill, t, type Word } from "../locales";
import {
  FROM_WORD,
  firstPick,
  kept,
  mayLeave,
  placed,
  taken,
  troubleOf,
  warnedOn,
} from "../plugins/keeping";
import Modal from "./Modal";
import PluginAsked, { PluginMayLeave, PluginWarned } from "./PluginAsked";
import { mild, strong } from "./Rows";

interface Props {
  card: Card;
  places: Places | null;
  onClose: () => void;
  onInstalled: (name: string) => void;
}

const picksOf = (card: Card, places: Places | null): Record<string, string> =>
  Object.fromEntries(
    [...card.required, ...card.optional].flatMap((one) => {
      const pick =
        places && one.chosen
          ? firstPick(one, one.chosen === "list" ? places.lists : places.folders)
          : undefined;
      return pick ? [[one.key, pick]] : [];
    }),
  );

const AGENTS_IN: Record<DocumentType["agents"], Word> = {
  write: "pluginDocWrite",
  add: "pluginDocAdd",
  nothing: "pluginDocNothing",
};

const limitsOf = (one: DocumentType): Word[] => [
  AGENTS_IN[one.agents],
  ...(one.attach || one.agents === "nothing" ? [] : (["pluginDocNoFiles"] as const)),
  ...(one.madeBy === "person" ? (["pluginDocByYou"] as const) : []),
  ...(one.madeBy === "plugin" ? (["pluginDocByPlugin"] as const) : []),
];

export default function PluginInstall({ card, places, onClose, onInstalled }: Props) {
  const [way, setWay] = useState<Way>("required");
  const [read, setRead] = useState(false);
  const [within, setWithin] = useState(() => picksOf(card, places));
  const [busy, setBusy] = useState(false);
  const [trouble, setTrouble] = useState<string>();
  const [stale, setStale] = useState(false);
  const warning = warnedOn(card, way);
  const asked = taken(card, way);
  const ready = placed(asked, within) && (!warning || read) && !busy && !stale;

  const choose = (next: Way) => {
    setWay(next);
    setRead(false);
  };
  const pick = (id: string) => (place: string) => setWithin((was) => ({ ...was, [id]: place }));

  const install = () => {
    setBusy(true);
    setTrouble(undefined);
    pluginInstall(card.print, way, Boolean(warning) && read, kept(asked, within))
      .then(() => onInstalled(card.name))
      .catch((problem) => {
        setStale((problem as { code?: unknown } | undefined)?.code === "lookAgain");
        setTrouble(troubleOf(problem));
      })
      .finally(() => setBusy(false));
  };

  return (
    <Modal title={fill("pluginInstallTitle", card.name)} wide onClose={onClose}>
      <p className="text-[12.5px] text-faint">
        {fill("pluginVersion", card.version)} · {card.id}
      </p>
      {card.description && (
        <p className="mt-2 text-[13px] leading-relaxed whitespace-pre-line">{card.description}</p>
      )}
      <p
        className={`mt-2 text-[12.5px] ${card.provenance === "loose" ? "text-hue-amber" : "text-soft"}`}
      >
        {t(FROM_WORD[card.provenance])}
      </p>

      <h3 className="mt-4 text-[12.5px] font-semibold text-soft">{t("pluginAsksRequired")}</h3>
      {card.required.length === 0 ? (
        <p className="py-2 text-[13px] text-faint">{t("pluginAsksNothing")}</p>
      ) : (
        <ul>
          {card.required.map((one) => (
            <PluginAsked
              key={one.key}
              asked={one}
              places={places}
              picked={within[one.key]}
              onPick={pick(one.key)}
            />
          ))}
        </ul>
      )}

      {card.optional.length > 0 && (
        <>
          <h3 className="mt-4 text-[12.5px] font-semibold text-soft">{t("pluginAsksOptional")}</h3>
          <ul>
            {card.optional.map((one) => (
              <PluginAsked
                key={one.key}
                asked={one}
                places={places}
                picked={within[one.key]}
                onPick={way === "all" ? pick(one.key) : undefined}
              />
            ))}
          </ul>
          <fieldset className="mt-3 flex flex-col gap-1.5 text-[13px]">
            {(["required", "all"] as const).map((one) => (
              <label key={one} className="flex items-center gap-2">
                <input
                  type="radio"
                  name="plugin-way"
                  checked={way === one}
                  onChange={() => choose(one)}
                />
                {t(one === "all" ? "pluginWayAll" : "pluginWayRequired")}
              </label>
            ))}
          </fieldset>
        </>
      )}

      {card.withheld.length > 0 && (
        <>
          <h3 className="mt-4 text-[12.5px] font-semibold text-faint">{t("pluginWithheld")}</h3>
          <ul className="opacity-70">
            {card.withheld.map((one) => (
              <PluginAsked key={one.key} asked={one} />
            ))}
          </ul>
        </>
      )}

      {card.linked.length > 0 && (
        <>
          <h3 className="mt-4 text-[12.5px] font-semibold text-soft">{t("pluginLinked")}</h3>
          <ul data-linked>
            {card.linked.map((one) => (
              <li key={one} className="break-all font-mono text-[11.5px] leading-relaxed">
                {one}
              </li>
            ))}
          </ul>
          <p className="mt-1 text-[11.5px] text-faint">{t("pluginLinkedAsked")}</p>
        </>
      )}

      {card.documents.length > 0 && (
        <>
          <h3 className="mt-4 text-[12.5px] font-semibold text-soft">{t("pluginDocuments")}</h3>
          <ul data-documents>
            {card.documents.map((one) => (
              <li key={one.kind} className="py-1 text-[13px] leading-relaxed">
                <span className="break-all font-mono text-[11.5px]">{one.kind}</span>
                <span className="block">{limitsOf(one).map(t).join(" ")}</span>
              </li>
            ))}
          </ul>
          <p className="mt-1 text-[11.5px] text-faint">{t("pluginDocumentsWhy")}</p>
        </>
      )}

      {mayLeave(asked) && <PluginMayLeave />}
      {warning && <PluginWarned warning={warning} read={read} onRead={setRead} named />}

      {trouble && (
        <p role="alert" className="mt-3 text-[12.5px] text-urgent">
          {trouble}
        </p>
      )}

      <div className="mt-5 flex justify-end gap-2">
        <button type="button" onClick={onClose} className={mild}>
          {t("pluginDontInstall")}
        </button>
        <button type="button" onClick={install} disabled={!ready} className={strong}>
          {t("pluginInstallGo")}
        </button>
      </div>
    </Modal>
  );
}
