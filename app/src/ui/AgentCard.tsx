import { useState } from "react";
import { type Place, type Said, tistyMemory, touched } from "../agentDocs";
import { skillLacks, skillOf, withHeaderIn } from "../agentFronts";
import { folderShown } from "../agentsSync";
import type { Folded } from "../api/documents";
import { asLink } from "../copying";
import { fill, t } from "../locales";
import { useCardHere } from "../plugins/cards";
import PluginCard, { CardBy } from "../plugins/PluginCard";
import {
  Action,
  HereNote,
  Link,
  LinkedFact,
  PauseMenu,
  Pill,
  STATE,
  WhenFact,
} from "./AgentCardParts";
import { NativeFacts, NativeNotes } from "./AgentNative";
import ProposalAsk, { ProposalLeft } from "./AgentProposalAsk";
import { SharedFact, SharedWindows } from "./AgentShared";
import { assistantPill } from "./AssistantMark";
import { whenRow } from "./agentFile";
import FileChoice, { bringWord } from "./FileChoice";
import Glyph from "./Glyph";
import { askHookRegister, HookRegisterAsked } from "./HookSeats";
import HookWhenAsk from "./HookWhenAsk";
import type { Anchor } from "./menuKeys";
import SkillHeadAsk from "./SkillHeadAsk";
import SkillUse from "./SkillUse";
import SkillWhomChange from "./SkillWhomChange";
import { useSharedRow } from "./sharedRow";
import { type AgentShelf, type CardHands, type CardProps, useAgentCard } from "./useAgentCard";

const SHARED_RULE_NAME = /^[a-z0-9-]{1,64}\.md$/;

const KIND = {
  rule: "agentRule",
  skill: "agentSkill",
  memory: "agentMemory",
  hook: "agentHook",
} as const;

const ORDER: readonly Said["state"][] = [
  "both",
  "outside",
  "unproven",
  "held",
  "unled",
  "broken",
  "linked",
  "unreadable",
  "noConsent",
  "off",
  "empty",
  "pending",
  "synced",
];

const worst = (places: readonly Place[]): Said["state"] | null =>
  ORDER.find((state) => places.some((one) => one.said.state === state)) ?? null;

interface Props {
  readonly card: CardProps;
  readonly shelf: AgentShelf;
  readonly body: string;
  readonly onEarlier?: () => void;
  /** Writes the whole document: a hook's moment and a skill's header change apart from the words. */
  readonly onRewrite?: (body: string) => void;
}

function TheirsNotes({ hands }: { hands: CardHands }) {
  const units = new Map<string, Place>();
  for (const one of hands.props.doc.places)
    if (one.theirs && !units.has(one.theirs.unit)) units.set(one.theirs.unit, one);
  return (
    <>
      {[...units.entries()].map(([unit, one]) => {
        const choose = (keep: boolean) => void hands.theirs(one, keep);
        return (
          <div key={unit} className="mt-3 text-[12.5px] text-hue-amber">
            <p>{fill(one.theirs?.kept ? "agentTheirsKept" : "agentTheirsAsks", one.named)}</p>
            <p className="text-soft">{unit}</p>
            <div className="mt-2 flex flex-wrap gap-2">
              {!one.theirs?.kept && (
                <Action
                  glyph="done"
                  label={fill("agentTheirsKeep", one.named)}
                  onClick={() => choose(true)}
                />
              )}
              <Action glyph="pencil" label={t("agentTheirsWrite")} onClick={() => choose(false)} />
            </div>
          </div>
        );
      })}
    </>
  );
}

const HEAD_SAID = { unread: "skillHeadUnread", unclosed: "skillHeadUnclosed" } as const;

function HeadNote({
  body,
  hands,
  onRepair,
}: {
  body: string;
  hands: CardHands;
  onRepair?: () => void;
}) {
  const split = skillOf(hands.props.doc, body);
  const trouble = split?.trouble;
  if (!trouble) return null;
  const lacks = skillLacks(hands.props.doc, body);
  return (
    <div className="mt-3 text-[12.5px] text-hue-amber">
      {trouble === "unread" || trouble === "unclosed" ? (
        <p>{t(HEAD_SAID[trouble])}</p>
      ) : (
        <p>{fill("agentSkillLacks", lacks.join(", "))}</p>
      )}
      {onRepair && (
        <div className="mt-2 flex">
          <Action glyph="pencil" label={t("skillHeadRepair")} onClick={onRepair} />
        </div>
      )}
    </div>
  );
}

function Notices({
  hands,
  body,
  onRepair,
}: {
  hands: CardHands;
  body: string;
  onRepair?: () => void;
}) {
  const { doc } = hands.props;
  return (
    <>
      {doc.places.length === 0 && (doc.here === "applied" || doc.here === "away") && (
        <p className="mt-3 text-[12.5px] text-soft">{t("agentNowhere")}</p>
      )}
      {doc.folderOff && <p className="mt-3 text-[12.5px] text-soft">{t("agentFolderOff")}</p>}
      <HereNote
        here={doc.here}
        called={doc.called}
        rivals={doc.rivals}
        agreeing={doc.agreeing}
        onTake={hands.take}
        onAgree={hands.agree}
        onSettle={hands.settle}
      />
      <ProposalAsk
        hands={hands}
        onRegister={
          doc.kind === "hook" && doc.here !== "otherComputer"
            ? () => askHookRegister(hands.props.file)
            : undefined
        }
      />
      {!hands.takes && !doc.proposal && doc.places.some(touched) && (
        <p className="mt-3 text-[12.5px] text-hue-amber">{t("agentLockedActs")}</p>
      )}
      <HeadNote body={body} hands={hands} onRepair={onRepair} />
      <TheirsNotes hands={hands} />
      {doc.kind === "rule" && doc.level === "global" && !SHARED_RULE_NAME.test(doc.name) && (
        <p className="mt-3 text-[12.5px] text-hue-amber">{t("agentRuleNameUnfit")}</p>
      )}
    </>
  );
}

/** What stays over the document where Agents is off: a proposal that waited, and the card of the plugin that shows the folder. */
export function AgentLeft(props: { card: CardProps; shelf: AgentShelf }) {
  return (
    <div className="lent-above">
      <ProposalLeft {...props} />
      <AgentCardLent {...props} />
    </div>
  );
}

/** The card of the plugin that shows the folder, where Agents is off and Tisty draws none of its own. */
function AgentCardLent({ card, shelf }: { card: CardProps; shelf: AgentShelf }) {
  const hands = useAgentCard(card, shelf);
  const lent = useCardHere(card.file, JSON.stringify([card.locked, card.doc.here]));
  if (!lent.mounted) return null;
  return (
    <div>
      <CardBy mounted={lent.mounted} />
      <PluginCard
        file={card.file}
        mounted={lent.mounted}
        locked={card.locked}
        editing={card.editing}
        rowsAbove={false}
        stands={JSON.stringify(card.doc)}
        onBefore={hands.before}
        onWritten={hands.written}
        places={card.doc.places.map((one) => one.at)}
        onMenu={() => undefined}
        onFailed={lent.failed}
      />
    </div>
  );
}

function Choice({ hands }: { hands: CardHands }) {
  const shown = hands.shown;
  if (!shown) return null;
  const place = hands.props.doc.places.find((one) => one.at === shown.place.at) ?? shown.place;
  const closing = (then: () => void) => () => {
    hands.closeFile();
    then();
  };
  return (
    <FileChoice
      doc={hands.props.doc}
      place={place}
      text={shown.text}
      bring={bringWord(place, hands.takes)}
      overwrite={!hands.own && hands.takes && touched(place)}
      onBring={closing(() => hands.bring(place))}
      onOverwrite={closing(() => hands.overwrite(place))}
      onClose={hands.closeFile}
    />
  );
}

// Over a card that says something, the box of Tisty's rows stays open below and the card closes it.
const GOES_ON =
  "rounded-t-[10px] group-not-has-[[data-card]:not([data-empty])]/facts:rounded-b-[10px] group-has-[[data-card]:not([data-empty])]/facts:pb-0 group-has-[[data-card]:not([data-empty])]/facts:[&>:last-child]:border-b";

export default function AgentCard({ card, shelf, body, onEarlier, onRewrite }: Props) {
  const hands = useAgentCard(card, shelf);
  const [whomAsked, setWhomAsked] = useState<{ toAll: boolean } | null>(null);
  const [whenAsked, setWhenAsked] = useState(false);
  const [headAsked, setHeadAsked] = useState(false);
  const [menu, setMenu] = useState<{ place: Place; point: Anchor } | null>(null);
  const seated = !hands.own && card.doc.here !== "otherComputer";
  const writable = seated && !card.locked && onRewrite !== undefined;
  const timed = card.doc.kind === "hook" && writable;
  const skill = skillOf(card.doc, body);
  const headed = skill !== null && writable;
  const shared = useSharedRow(card.id, hands.failed, card.onKeep);
  const { doc } = card;
  const state = worst(doc.places);
  const lent = useCardHere(card.file, JSON.stringify([card.locked, doc.here]));
  const whole = !lent.waiting && !lent.mounted;
  const head = skill && skill.trouble === null && (
    <LinkedFact label={t("skillHead")} value={skill.header.name}>
      {headed && <Link label={t("skillHeadChange")} onClick={() => setHeadAsked(true)} />}
    </LinkedFact>
  );
  const onWhen = timed ? () => setWhenAsked(true) : undefined;
  const runs = doc.kind === "hook" && <WhenFact row={whenRow(body)} onWhen={onWhen} />;
  const kept = !whole && Boolean(head || runs || (shared.shared && shared.panel?.kind === "held"));
  // One signed with another's name starts below it, so no row of Tisty's reads as the plugin's.
  const joined = kept && lent.mounted?.official === true;
  const lentCard = lent.mounted && (
    <PluginCard
      file={card.file}
      mounted={lent.mounted}
      locked={card.locked}
      editing={card.editing}
      rowsAbove={joined}
      stands={JSON.stringify(doc)}
      onBefore={hands.before}
      onWritten={hands.written}
      places={doc.places.map((one) => one.at)}
      onMenu={(at, point) => {
        const place = doc.places.find((one) => one.at === at);
        if (place && hands.turnable(place)) setMenu({ place, point });
      }}
      onFailed={lent.failed}
    />
  );
  return (
    <section
      className="agent-card mx-auto w-full max-w-[760px] border-x border-line bg-sheet px-4 pt-1 pb-3"
      aria-label={t("agentCard")}
    >
      <div className="flex flex-wrap items-center gap-2">
        <Pill tone="text-hue-purple bg-hue-purple/10">
          {t(tistyMemory(doc) ? "agentMemory" : KIND[doc.kind])}
        </Pill>
        {doc.kind !== "skill" && (
          <Pill tone={assistantPill(doc.level)}>
            {doc.named ?? t(doc.kind === "rule" ? "agentForAll" : "agentGlobal")}
          </Pill>
        )}
        {state && (
          <Pill tone={STATE[state].tone} glyph={STATE[state].glyph}>
            {t(STATE[state].word)}
          </Pill>
        )}
        {doc.proposal && (
          <Pill tone="text-hue-purple bg-hue-purple/10" glyph="pencil">
            {t("agentProposalPill")}
          </Pill>
        )}
      </div>
      <h2 className="mt-2.5 text-[21px] font-medium text-ink">{doc.label}</h2>
      {doc.own.about && <p className="mt-0.5 text-[12.5px] text-soft">{doc.own.about}</p>}
      {hands.own && (
        <p className="mt-1.5 text-[12.5px] text-soft">
          {t("agentMemoryOwn")}
          {/* Only this computer's folder makes a new document a rule its agent reads. */}
          {doc.here !== "otherMemory" &&
            doc.here !== "otherComputer" &&
            ` ${t("agentMemoryRules")}`}
        </p>
      )}
      {whole && (
        <NativeFacts
          card={card}
          hands={hands}
          body={body}
          seated={seated}
          onEarlier={onEarlier}
          onWhom={
            doc.kind === "skill" && doc.here !== "otherComputer" && !card.locked
              ? (toAll) => setWhomAsked({ toAll })
              : undefined
          }
          onWhen={onWhen}
        >
          {head}
          {skill && doc.here !== "otherComputer" && <SkillUse name={doc.name} />}
          <SharedFact shared={shared} />
        </NativeFacts>
      )}
      <div className="group/facts">
        {kept && (
          <dl
            className={`mt-3 bg-desk px-3.5 py-1 text-[12.5px] ${joined ? GOES_ON : "rounded-[10px]"}`}
          >
            {runs}
            {head}
            <SharedFact shared={shared} />
          </dl>
        )}
        {lent.mounted && <CardBy mounted={lent.mounted} />}
        {lentCard}
      </div>
      <Notices hands={hands} body={body} onRepair={headed ? () => setHeadAsked(true) : undefined} />
      {whole && <NativeNotes hands={hands} body={body} />}
      {menu && (
        <PauseMenu
          at={menu.point}
          place={menu.place}
          turn={hands.turn}
          named={menu.place.folder || menu.place.at}
          onClose={() => setMenu(null)}
        />
      )}
      <SharedWindows shared={shared} id={card.id} title={doc.label} onError={hands.failed} />
      {hands.shown && <Choice hands={hands} />}
      {doc.kind === "hook" && seated && (
        <HookRegisterAsked key={card.file} file={card.file} onFailed={hands.failed} />
      )}
      {whomAsked && (
        <SkillWhomChange
          file={card.file}
          name={doc.name.split("/")[0] ?? doc.name}
          level={doc.level}
          start={whomAsked.toAll ? "global" : undefined}
          onClose={() => setWhomAsked(null)}
        />
      )}
      {headed && headAsked && (
        <SkillHeadAsk
          title={doc.label}
          folder={doc.name.split("/")[0] ?? doc.name}
          header={skill.header}
          onKeep={(header) => {
            setHeadAsked(false);
            onRewrite?.(withHeaderIn(body, header));
          }}
          onClose={() => setHeadAsked(false)}
        />
      )}
      {timed && whenAsked && (
        <HookWhenAsk
          name={doc.label}
          body={body}
          onKeep={(next) => {
            setWhenAsked(false);
            onRewrite?.(next);
          }}
          onClose={() => setWhenAsked(false)}
        />
      )}
    </section>
  );
}

interface Buttons {
  readonly card: CardProps;
  readonly shelf: AgentShelf;
  readonly onEarlier?: () => void;
}

// Under the words, so they stay at hand however long the file is.
export function AgentButtons({ card, shelf, onEarlier }: Buttons) {
  const hands = useAgentCard(card, shelf);
  const { doc, editing, locked, onEdit } = card;
  const single = hands.single;
  const turnable = doc.kind === "skill" ? [] : doc.places.filter(hands.turnable);
  const pauses = (place: Place) => place.said.state !== "off";
  // Where the edit would be, a quiet word on why there is none.
  const readOnly = hands.own
    ? doc.named
      ? fill("agentReadOnlyMemory", doc.named)
      : t("agentReadOnlyAgent")
    : doc.here === "otherComputer"
      ? t("agentReadOnlyElsewhere")
      : null;
  return (
    <nav
      aria-label={t("agentCardActions")}
      className="sticky bottom-0 z-[2] mx-auto mb-4 flex w-full max-w-[760px] flex-wrap gap-2 rounded-b-[10px] border border-line border-t-hair bg-sheet px-4 py-3"
    >
      {!hands.own && !locked && doc.here !== "otherComputer" && (
        <Action
          glyph={editing ? "done" : "pencil"}
          label={t(editing ? "agentDoneEditing" : "agentEdit")}
          onClick={() => onEdit(!editing)}
        />
      )}
      {readOnly && (
        <span className="flex items-center gap-1.5 px-1 text-[12.5px] text-soft">
          <Glyph name="lock" className="h-[13px] w-[13px]" />
          {readOnly}
        </span>
      )}
      {onEarlier && <Action glyph="history" label={t("agentFileHistory")} onClick={onEarlier} />}
      <Action
        glyph="link"
        label={t("copyLink")}
        onClick={() => void asLink(card.file).catch(hands.failed)}
      />
      {turnable.map((place) => (
        <Action
          key={place.at}
          glyph={pauses(place) ? "pause" : "refresh"}
          label={
            single
              ? fill(pauses(place) ? "agentPauseSync" : "agentResumeSync", place.named)
              : fill(pauses(place) ? "agentPause" : "agentResume", place.named)
          }
          onClick={() => hands.turn(place)}
        />
      ))}
    </nav>
  );
}

interface Trail {
  readonly trail: readonly Folded[];
  readonly onFolder?: (id: string | null) => void;
}

export function AgentTrail({ trail, onFolder }: Trail) {
  return (
    <nav
      aria-label={t("agentTrail")}
      className="flex min-w-0 items-center gap-1 truncate text-soft"
    >
      {trail.map((one, n) => (
        <span key={one.id} className="flex min-w-0 items-center gap-1">
          {n > 0 && <span className="text-faint">/</span>}
          <button
            type="button"
            onClick={() => onFolder?.(one.id)}
            className="truncate hover:text-ink hover:underline"
          >
            {folderShown(one, trail)}
          </button>
        </span>
      ))}
    </nav>
  );
}
