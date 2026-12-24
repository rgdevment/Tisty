import type {
  AgentDoc,
  AgentPlace as Place,
  AgentPlaceState as Said,
  AgentWhom as Whom,
} from "tisty-api";
import {
  backupsSaid,
  formatOf,
  forWhom,
  noteOf,
  readersOf,
  sizeOf,
  syncsOf,
  wroteOf,
} from "../facts";
import { stamped } from "../format";
import type { Icon } from "../icons";
import { fill, t, type Word } from "../locales";
import { fileSaid } from "../places";
import { skillOf } from "../skillHead";
import { costSaid, unseenSaid, usesSaid } from "../skillUse";
import { copyPath, openMenu, setHere } from "../tisty";
import type { Rights } from "./Card";
import Glyph from "./Glyph";
import HookFacts from "./HookFacts";
import KeptCopies from "./KeptCopies";
import { Chips, Fact, Link, Pill } from "./parts";
import type { Hands, Read } from "./useCard";
import { type Fold, useFold } from "./useFold";
import WhomAsk, { whomOf } from "./WhomAsk";

const GREEN = "text-hue-green bg-hue-green/10";
const AMBER = "text-hue-amber bg-hue-amber/10";
const RED = "text-hue-red bg-hue-red/10";
const QUIET = "text-soft bg-hover";

const STATE: Record<Said["kind"], { word: Word; tone: string; glyph: Icon }> = {
  synced: { word: "agentSynced", tone: GREEN, glyph: "done" },
  pending: { word: "agentPending", tone: QUIET, glyph: "refresh" },
  held: { word: "agentHeldPill", tone: AMBER, glyph: "pause" },
  unled: { word: "agentPaused", tone: AMBER, glyph: "pause" },
  unproven: { word: "agentUnproven", tone: AMBER, glyph: "alert" },
  outside: { word: "agentOutside", tone: AMBER, glyph: "alert" },
  both: { word: "agentBoth", tone: RED, glyph: "alert" },
  off: { word: "agentPaused", tone: QUIET, glyph: "pause" },
  "no-consent": { word: "agentNotAllowed", tone: QUIET, glyph: "lock" },
  empty: { word: "agentNothing", tone: QUIET, glyph: "alert" },
  linked: { word: "agentLinkedFile", tone: RED, glyph: "alert" },
  broken: { word: "agentBroken", tone: RED, glyph: "alert" },
  fronted: { word: "agentFronted", tone: QUIET, glyph: "alert" },
  unreadable: { word: "agentUnreadable", tone: RED, glyph: "alert" },
};

const MENU_BELOW = 4;

interface Props {
  readonly id: string;
  readonly read: Read;
  readonly rights: Rights;
  readonly hands: Hands;
  // Tisty's own rows lie right above, in the same box.
  readonly goesOn?: boolean;
}

function CopyPath({ at, hands }: Readonly<{ at: string; hands: Hands }>) {
  return (
    <button
      type="button"
      title={t("agentCopyPath")}
      aria-label={t("agentCopyPath")}
      onClick={() => void copyPath(at).catch(hands.failed)}
      className="shrink-0 rounded-md p-0.5 text-faint hover:bg-hover hover:text-ink"
    >
      <Glyph name="copy" className="h-[13px] w-[13px]" />
    </button>
  );
}

function CopyMore({ at, hands }: Readonly<{ at: string; hands: Hands }>) {
  return (
    <button
      type="button"
      title={t("agentCopyMore")}
      aria-label={t("agentCopyMore")}
      aria-haspopup="menu"
      onClick={(e) => {
        const box = e.currentTarget.getBoundingClientRect();
        void openMenu(at, box.left, box.bottom + MENU_BELOW).catch(hands.failed);
      }}
      className="shrink-0 rounded-md p-0.5 text-faint hover:bg-hover hover:text-ink"
    >
      <Glyph name="more" className="h-[13px] w-[13px]" />
    </button>
  );
}

function SeeKept({
  place,
  rights,
  fold,
}: Readonly<{ place: Place; rights: Rights; fold: Fold<true> }>) {
  if (place.copies.length === 0 || !rights.see) return null;
  const open = fold.open !== null;
  return (
    <>
      {" · "}
      <Link
        label={t("agentSee")}
        expanded={open}
        opener={fold.opener}
        onClick={() => (open ? fold.close() : fold.setOpen(true))}
      />
    </>
  );
}

function Folder({
  id,
  doc,
  place,
  rights,
  hands,
}: Readonly<{ id: string; doc: AgentDoc; place: Place; rights: Rights; hands: Hands }>) {
  const fold = useFold<true>();
  const state = STATE[place.state.kind];
  const told = [
    place.readers.length > 1 && t("agentTogether"),
    sizeOf(doc, place)?.value,
    backupsSaid(place),
  ];
  return (
    <div className="border-b border-hair py-2 last:border-b-0">
      <dt className="flex items-center gap-1.5">
        <code
          className="min-w-0 flex-1 truncate font-mono text-[11.5px]"
          title={fileSaid(place.path)}
        >
          {fileSaid(place.folder || place.path)}
        </code>
        <Pill tone={state.tone} glyph={state.glyph}>
          {t(state.word)}
        </Pill>
        {rights.copy && <CopyPath at={place.path} hands={hands} />}
        {!doc.folderOff && place.state.kind !== "no-consent" && (
          <CopyMore at={place.path} hands={hands} />
        )}
      </dt>
      <dd className="m-0">
        <div className="mt-1 flex flex-wrap items-center gap-1">
          <Chips names={place.readers.length > 0 ? place.readers : [place.name]} />
        </div>
        <p className="mt-1 text-[11.5px] text-faint">
          {told.filter(Boolean).join(" · ")}
          <SeeKept place={place} rights={rights} fold={fold} />
        </p>
        {fold.open && <KeptCopies id={id} doc={doc} place={place} rights={rights} hands={hands} />}
      </dd>
    </div>
  );
}

function FileRows({
  id,
  doc,
  place,
  rights,
  hands,
}: Readonly<{ id: string; doc: AgentDoc; place: Place; rights: Rights; hands: Hands }>) {
  const fold = useFold<true>();
  const single = doc.places.length === 1;
  const named = (alone: Word, many: Word) => (single ? t(alone) : fill(many, place.name));
  const note = noteOf(doc, place);
  const size = sizeOf(doc, place);
  return (
    <>
      <div className="flex items-baseline justify-between gap-4 border-b border-hair py-1.5">
        <dt className="shrink-0 text-soft">{named("agentFileAt", "agentFileAtFor")}</dt>
        <dd className="m-0 min-w-0 text-right text-ink">
          <span className="flex items-center justify-end gap-1.5">
            <code className="min-w-0 truncate font-mono text-[11.5px]" title={fileSaid(place.path)}>
              {fileSaid(place.path)}
            </code>
            {rights.copy && <CopyPath at={place.path} hands={hands} />}
          </span>
          {note && <span className="block text-[11.5px] text-faint">{note}</span>}
        </dd>
      </div>
      {size && <Fact label={named("agentFileSize", "agentFileSizeFor")} {...size} />}
      <div className="flex items-baseline justify-between gap-4 border-b border-hair py-1.5 last:border-b-0">
        <dt className="shrink-0 text-soft">{named("agentFileBackups", "agentFileBackupsFor")}</dt>
        <dd className="m-0 min-w-0 text-right text-ink">
          {backupsSaid(place)}
          <SeeKept place={place} rights={rights} fold={fold} />
        </dd>
      </div>
      {fold.open && (
        <div>
          <dt className="sr-only">{t("agentFileBackups")}</dt>
          <dd className="m-0">
            <KeptCopies id={id} doc={doc} place={place} rights={rights} hands={hands} />
          </dd>
        </div>
      )}
    </>
  );
}

function SkillRows({ id, read, rights, hands }: Props) {
  const { doc } = read;
  const fold = useFold<Whom>();
  const asked = fold.open;
  const movable = rights.write && doc.here !== "other-computer";
  const from = whomOf(doc.level);
  const listed = (word: Word, names: readonly string[], tone?: "amber") =>
    names.length > 0 && <Fact label={t(word)} value={names.join(", ")} tone={tone} />;
  return (
    <>
      <Fact label={t("agentForWhom")} value={forWhom(doc)} opened={movable && asked !== null}>
        {movable && (
          <>
            <Link
              label={t("skillChangeWhom")}
              expanded={asked !== null}
              opener={fold.opener}
              onClick={() => (asked === null ? fold.setOpen(from) : fold.close())}
            />
            {from !== "global" && asked === null && (
              <Link
                label={t("skillGiveAll")}
                disabled={hands.busy}
                onClick={() => fold.setOpen("global")}
              />
            )}
          </>
        )}
      </Fact>
      {movable && asked !== null && (
        <WhomAsk id={id} doc={doc} start={asked} hands={hands} onClose={fold.close} />
      )}
      {listed("agentMissed", doc.missed, "amber")}
      {listed("agentUnasked", doc.unasked)}
      {listed("agentAbsent", doc.absent)}
      {doc.places.map((one) => (
        <Folder key={one.path} id={id} doc={doc} place={one} rights={rights} hands={hands} />
      ))}
    </>
  );
}

function SkillFoot({ id, read, rights, hands }: Props) {
  const { doc, body, meter } = read;
  const skill = skillOf(doc, body);
  const unseen = meter && unseenSaid(meter);
  return (
    <>
      {doc.here === "applied" && rights.write && (
        <Fact label={t("agentHookSeatHere")} value={t("agentSkillApplied")}>
          <Link
            label={t("agentSkillLeave")}
            disabled={hands.busy}
            onClick={() => void hands.ask(() => setHere(id, false))}
          />
        </Fact>
      )}
      {skill && meter && doc.here !== "other-computer" && (
        <>
          <Fact label={t("skillUseLabel")} value={usesSaid(meter)}>
            {unseen && <span className="basis-full text-soft">{unseen}</span>}
          </Fact>
          <Fact label={t("skillCostLabel")} value={costSaid(meter)} />
        </>
      )}
    </>
  );
}

export default function Facts(props: Props) {
  const { read, rights, hands, goesOn } = props;
  const { doc, body } = read;
  const wrote = wroteOf(doc.places);
  return (
    <dl
      aria-label={t("agentFileTitle")}
      className={`m-0 bg-desk px-3.5 text-[12.5px] ${goesOn ? "rounded-b-[10px] pb-1" : "rounded-[10px] py-1"}`}
    >
      {doc.kind === "skill" ? (
        <SkillRows {...props} />
      ) : (
        <>
          {doc.missed.length > 0 && (
            <Fact label={t("agentMissed")} value={doc.missed.join(", ")} tone="amber" />
          )}
          {doc.kind !== "hook" && (
            <Fact
              label={t("agentFileReads")}
              value={readersOf(doc.places).join(", ") || t("agentFileNobody")}
            />
          )}
          {doc.places.map((one) => (
            <FileRows
              key={one.path}
              id={props.id}
              doc={doc}
              place={one}
              rights={rights}
              hands={hands}
            />
          ))}
        </>
      )}
      <Fact label={t("agentFileFormat")} value={formatOf(doc, body)} />
      {wrote && <Fact label={t("agentFileWrote")} value={stamped(wrote)} />}
      {doc.kind !== "hook" && <Fact label={t("agentFileSyncs")} value={syncsOf(doc)} />}
      {doc.own.fields.map(({ name, value }) => (
        <Fact key={name} label={name} value={value} small />
      ))}
      {doc.own.raw !== null && (
        <pre className="m-0 border-b border-hair py-1.5 font-mono text-[11.5px] break-words whitespace-pre-wrap text-soft last:border-b-0">
          {doc.own.raw}
        </pre>
      )}
      {doc.kind === "skill" && <SkillFoot {...props} />}
      {doc.kind === "hook" && <HookFacts {...props} />}
    </dl>
  );
}
