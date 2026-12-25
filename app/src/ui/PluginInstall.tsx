import { useState } from "react";
import {
  type Asked,
  type Card,
  type DocumentType,
  type Places,
  pluginInstall,
  type Warning,
} from "../api/pluginKeeping";
import { fill, t, type Word } from "../locales";
import {
  basic,
  canOf,
  FROM_WORD,
  firstPick,
  kept,
  mayLeave,
  mustPick,
  reachSaid,
  saidOf,
  taken,
  troubleOf,
  warningFor,
} from "../plugins/keeping";
import { updated } from "../plugins/updating";
import Glyph from "./Glyph";
import Modal from "./Modal";
import PluginAsked, { Badge, PluginMayLeave, PluginWarned } from "./PluginAsked";
import PluginLastWarning from "./PluginLastWarning";
import PluginMark from "./PluginMark";
import PluginTerms from "./PluginTerms";
import { mild, strong } from "./Rows";

interface Props {
  card: Card;
  places: Places | null;
  /** What the one it takes the place of was already given. */
  has?: readonly Asked[];
  /** The name of the one it takes the place of. */
  over?: string;
  /** The one it takes the place of stays closed until this is answered. */
  waits?: boolean;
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

const toggled = (all: string[], key: string, on: boolean) =>
  on ? [...all, key] : all.filter((one) => one !== key);

function Taken({
  label,
  on,
  onTake,
}: {
  label: string;
  on: boolean;
  onTake: (on: boolean) => void;
}) {
  return (
    <input
      type="checkbox"
      aria-label={label}
      checked={on}
      onChange={(event) => onTake(event.target.checked)}
      className="mt-0.5 shrink-0"
    />
  );
}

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

const named = (one: Asked): string => {
  const reach = reachSaid(one);
  return reach ? `${canOf(one.id)} (${reach})` : canOf(one.id);
};

function Folded({ said, all }: { said: Word; all: readonly Asked[] }) {
  return (
    <details data-folded={said} className="group border-b border-hair py-2">
      <summary className="-mx-1.5 flex cursor-pointer list-none items-start gap-2 rounded-md px-1.5 py-0.5">
        <Glyph
          name="chevron"
          className="mt-0.5 size-3.5 shrink-0 -rotate-90 text-soft transition-transform group-open:rotate-0 motion-reduce:transition-none"
        />
        <span className="min-w-0 flex-1">
          <span className="block text-[13px]">{fill(said, String(all.length))}</span>
          <span className="block text-[11.5px] text-faint">{all.map(named).join(" · ")}</span>
        </span>
        {said === "pluginBasics" && <Badge asked={all[0]} />}
      </summary>
      <ul className="mt-1.5 pl-5 [&>li:last-child]:border-b-0 [&>li:last-child]:pb-0">
        {all.map((one) => (
          <PluginAsked key={one.key} asked={one} />
        ))}
      </ul>
    </details>
  );
}

const GO = {
  install: ["pluginInstallGo", "pluginInstallGive"],
  update: ["pluginUpdate", "pluginPausedAllow"],
} as const satisfies Record<string, readonly [Word, Word]>;

const missing = (unread: readonly Asked[], unplaced: readonly Asked[]): string | undefined => {
  const all = (some: readonly Asked[]) => some.map((one) => canOf(one.id)).join(" · ");
  if (unread.length > 0) return fill("pluginMissingRead", all(unread));
  return unplaced.length > 0 ? fill("pluginMissingPlace", all(unplaced)) : undefined;
};

export default function PluginInstall({
  card,
  places,
  has = [],
  over,
  waits = false,
  onClose,
  onInstalled,
}: Props) {
  const [marked, setMarked] = useState<string[]>([]);
  const [accepted, setAccepted] = useState<string[]>([]);
  const [within, setWithin] = useState(() => picksOf(card, places));
  const [busy, setBusy] = useState(false);
  const [trouble, setTrouble] = useState<string>();
  const [stale, setStale] = useState(false);
  const [asking, setAsking] = useState(false);
  // One nobody reviewed has each risk accepted on its own; a signed one shows them once and takes them together.
  const loose = card.provenance === "loose";
  const was = card.replaces;
  const name = saidOf(card, "name");
  const description = saidOf(card, "description");
  const beside = taken(card, marked);
  const asked = [...card.required, ...beside];
  const leaves = mayLeave(asked);
  const leavesNow = !leaves && asked.length > 0 && mayLeave([...has, ...asked]);
  const riskOf = (one: Asked): Warning | null =>
    card.warnedRequired?.ids.includes(one.id) && one.required
      ? { class: one.class, ids: [one.id] }
      : warningFor(card.official, one);
  const risks = asked.filter(riskOf);
  const unread = loose ? risks.filter((one) => !accepted.includes(one.key)) : [];
  const unplaced = asked.filter((one) => mustPick(one) && !within[one.key]);
  const ready = unread.length === 0 && unplaced.length === 0 && !busy && !stale;
  const lacking = stale ? undefined : missing(unread, unplaced);
  const every = card.optional.every((one) => marked.includes(one.key));

  const mark = (key: string) => (on: boolean) => {
    setMarked((was) => toggled(was, key, on));
    setAccepted((was) => toggled(was, key, false));
  };
  const markAll = () => {
    const keys = card.optional.map((one) => one.key);
    setMarked(every ? [] : keys);
    if (every) setAccepted((was) => was.filter((key) => !keys.includes(key)));
  };
  const pick = (id: string) => (place: string) => setWithin((was) => ({ ...was, [id]: place }));

  const below = (one: Asked) => {
    const risk = riskOf(one);
    const out = leaves && one.id === "ui.sheets-others";
    if (!(risk && loose) && !out) return null;
    return (
      <>
        {out && <PluginMayLeave />}
        {risk && loose && (
          <PluginWarned
            warning={risk}
            read={accepted.includes(one.key)}
            onRead={(yes) => setAccepted((was) => toggled(was, one.key, yes))}
            alone
          />
        )}
      </>
    );
  };

  const folded = card.required.filter((one) => basic(one) && !below(one));
  const gives = card.optional.length > 0 ? "pluginInstallGivesMarked" : "pluginInstallGives";
  const basics = folded.length > 1 ? folded : [];

  const install = () => {
    setAsking(false);
    setBusy(true);
    setTrouble(undefined);
    const marked = {
      taken: (was ? asked : beside).map((one) => one.key),
      accepted: loose ? accepted : risks.map((one) => one.key),
      within: kept(asked, within),
      unverified: loose,
    };
    const done = was ? updated(card, marked) : pluginInstall(card.print, marked);
    done
      .then(() => onInstalled(name))
      .catch((problem) => {
        setStale((problem as { code?: unknown } | undefined)?.code === "lookAgain");
        setTrouble(troubleOf(problem));
      })
      .finally(() => setBusy(false));
  };

  const foot = (
    <>
      {trouble && (
        <p role="alert" className="mb-2.5 text-[12.5px] text-urgent">
          {trouble}
        </p>
      )}
      <div className="flex items-center justify-end gap-2">
        <p role="status" className="min-w-0 flex-1 text-[12.5px] leading-snug text-soft">
          {lacking ??
            (was
              ? waits
                ? t("pluginPausedStays")
                : fill("pluginUpdateCancelled", was)
              : risks.length > 0 && !loose && !stale
                ? t(gives)
                : null)}
        </p>
        <button type="button" onClick={onClose} className={`shrink-0 ${mild}`}>
          {t("cancel")}
        </button>
        <button
          type="button"
          onClick={loose ? () => setAsking(true) : install}
          disabled={!ready}
          className={`shrink-0 ${strong}`}
        >
          {t(GO[was ? "update" : "install"][risks.length > 0 && !loose ? 1 : 0])}
        </button>
      </div>
    </>
  );

  return (
    <>
      <Modal
        title={fill(was ? "pluginUpdateNamed" : "pluginInstallTitle", name)}
        wide
        uncalled
        onClose={onClose}
        foot={foot}
      >
        <p className="flex flex-wrap items-baseline gap-x-2 text-[12.5px] text-faint">
          <span className="[overflow-wrap:anywhere]">
            {[
              fill("pluginVersion", card.version),
              ...(loose ? [] : [fill("pluginBy", card.author)]),
              card.id,
            ].join(" · ")}
          </span>
          <PluginMark official={card.official} from={card.provenance} />
        </p>
        {!loose && !card.official && (
          <p className="mt-0.5 text-[11.5px] text-faint">{t(FROM_WORD[card.provenance])}</p>
        )}
        {!was && loose && (
          <p data-unreviewed="" className="mt-0.5 text-[11.5px] text-faint">
            {t("pluginInstallUnverified")}
          </p>
        )}
        {was && loose && (
          <p data-unproven="" className="mt-2 text-[13px] leading-relaxed">
            {fill("pluginUpdateUnproven", over ?? name)}
          </p>
        )}
        {!was && description && (
          <p className="mt-2 text-[13px] leading-relaxed whitespace-pre-line">{description}</p>
        )}

        {!(was && card.required.length === 0) && (
          <h3 className="mt-4 text-[12.5px] font-semibold text-soft">
            {t(was ? "pluginUpdateNeeds" : "pluginAsksRequired")}
          </h3>
        )}
        {card.required.length === 0 ? (
          !was && <p className="py-2 text-[13px] text-faint">{t("pluginAsksNothing")}</p>
        ) : (
          <>
            <p className="text-[11.5px] text-faint">{t("pluginAsksRequiredWhy")}</p>
            <ul>
              {card.required
                .filter((one) => !basics.includes(one))
                .map((one) => (
                  <PluginAsked
                    key={one.key}
                    asked={one}
                    places={places}
                    picked={within[one.key]}
                    onPick={pick(one.key)}
                    below={below(one)}
                  />
                ))}
            </ul>
            {basics.length > 0 && <Folded said="pluginBasics" all={basics} />}
          </>
        )}

        {card.optional.length > 0 && (
          <>
            <div className="mt-4 flex items-baseline gap-3">
              <h3 className="flex-1 text-[12.5px] font-semibold text-soft">
                {t("pluginAsksOptional")}
              </h3>
              {card.optional.length > 1 && (
                <button
                  type="button"
                  onClick={markAll}
                  className="rounded-md text-[12.5px] text-accent hover:underline"
                >
                  {t(every ? "pluginMarkNone" : "pluginMarkAll")}
                </button>
              )}
            </div>
            <p className="text-[11.5px] text-faint">{t("pluginAsksOptionalWhy")}</p>
            <ul>
              {card.optional.map((one) => {
                const on = beside.includes(one);
                return (
                  <PluginAsked
                    key={one.key}
                    asked={one}
                    places={places}
                    picked={within[one.key]}
                    onPick={on ? pick(one.key) : undefined}
                    below={on && below(one)}
                  >
                    <Taken label={canOf(one.id)} on={on} onTake={mark(one.key)} />
                  </PluginAsked>
                );
              })}
            </ul>
          </>
        )}

        {was && has.length > 0 && (
          <div className="mt-4">
            <Folded said="pluginUpdateHas" all={has} />
          </div>
        )}

        {leavesNow && <PluginMayLeave />}
        {risks.length > 0 && (
          <p className="mt-2">
            <PluginTerms />
          </p>
        )}

        {card.withheld.length > 0 && (
          <>
            <h3 className="mt-4 text-[12.5px] font-semibold text-faint">
              {t(loose ? "pluginWithheld" : "pluginWithheldOthers")}
            </h3>
            <ul>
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
      </Modal>
      {asking && (
        <PluginLastWarning
          name={name}
          updating={!!was}
          onClose={() => setAsking(false)}
          onInstall={install}
        />
      )}
    </>
  );
}
