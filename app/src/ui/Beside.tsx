import { useEffect, useMemo, useRef, useState } from "react";
import {
  type Design,
  type Facts,
  FONTS,
  fields,
  fontLaid,
  type Head,
  isOwn,
  type Leaf,
  overgrown,
  type Panel,
} from "tisty-editor/read";
import { folderShown } from "../agentsSync";
import { MEASURES, type Measure } from "../breadth";
import type { Citing } from "../citing";
import { asLink } from "../copying";
import type { Filed, Folded } from "../core";
import { type DocFacts, docFacts, type Paper } from "../core";
import { weigh } from "../format";
import { brainstormIn } from "../front";
import { unlikeSaid, waysOut } from "../leaving";
import { fill, t } from "../locales";
import { MEASURE_WORDS } from "../measureMenu";
import { type Mother, mothersOffered, type WithTask } from "../mothers";
import { useMinute } from "../today";
import { tongueName } from "../tongues";
import type { RightBar } from "../windowLook";
import { designing } from "./designing";
import LanguageReview from "./LanguageReview";
import Menu, { type Choice } from "./Menu";
import { dated, held, holdsOf } from "./paperFacts";
import ShareWay from "./ShareWay";
import SideFrame, { type SideAct, type SideGroup } from "./SideFrame";
import SidePanels from "./SidePanels";
import { shown, useSharedRow } from "./sharedRow";
import { often } from "./tagging";
import { citedPanel, useCited } from "./useCited";

export const trailed = (folders: Folded[], at: string | null): Folded[] => {
  const by = new Map(folders.map((one) => [one.id, one]));
  const walk: Folded[] = [];
  const seen = new Set<string>();
  for (let up = at; up && !seen.has(up); ) {
    seen.add(up);
    const one = by.get(up);
    if (!one) break;
    walk.unshift(one);
    up = one.parent;
  }
  return walk;
};

const earlierPanel = (onSee: () => void): Panel => ({
  kind: "held",
  key: "earlier",
  label: t("earlierTitle"),
  gist: t("earlierHere"),
  said: [t("earlierLocal")],
  acts: [{ key: "see", label: t("earlierSee"), onPick: onSee }],
});

// How long the words rest before the column counts them again.
const SETTLES = 300;
// Within this of the menu closing, a press on its button is the same press, not a new one.
const REOPENS = 400;

// Typing changes the words on every key; the column follows once they rest, and at once for another document.
const useSettled = <T,>(now: T, key: string): T => {
  const [held, setHeld] = useState({ key, now });
  useEffect(() => {
    const resting = setTimeout(() => setHeld({ key, now }), SETTLES);
    return () => clearTimeout(resting);
  }, [now, key]);
  return held.key === key ? held.now : now;
};

type Part = "index" | "design" | "links" | "facts" | "shared";

interface Props {
  shape: RightBar;
  /** The page had no room to stand aside, so the panel lies over it. */
  over?: boolean;
  title: string;
  paper: string;
  body: string;
  under?: string;
  tags: readonly string[];
  kept: number;
  heads: Head[];
  pages: Filed[];
  /** The document a page belongs to, so its column can take the person back. */
  up?: Filed;
  onPage?: (doc: Filed) => void;
  leaf: Paper;
  onLeaf: (leaf: Paper) => void;
  sheets?: boolean;
  landscape?: boolean;
  onSheets?: (on: boolean) => void;
  onLandscape?: (turned: boolean) => void;
  design?: Design;
  onDesign?: (design: Design) => void;
  measure?: Measure;
  /** Set only where the text's width means something; on sheets it waits, since the paper sets it. */
  onMeasure?: (measure: Measure) => void;
  making: boolean;
  /** Every body the document leaves with, its pages after it, read when the ways out are asked for. */
  bodies?: () => Promise<readonly string[] | null>;
  onCopy: () => void;
  onTakeOut: () => void;
  onApart: () => void;
  trail?: Folded[];
  onFolder?: (id: string | null) => void;
  /** The languages the document is told in, the one open now marked. */
  tongues?: readonly Filed[];
  onTongue?: (tongue: Filed) => void;
  onCited?: (one: Citing) => void;
  doc?: string;
  onError?: (problem: unknown) => void;
  onKeep?: () => Promise<unknown> | undefined;
  onEarlier?: () => void;
  withTask?: WithTask | null;
  namesTask?: boolean;
  onTask?: (id: string) => void;
  /** Names the task the document goes with, or lets it go with `null`. */
  onMother?: (task: string | null) => void;
  onBack?: () => void;
  onAgree?: () => void;
}

const motherSaid = (task: WithTask): string => {
  if (task.open) return t("motherOpen");
  return task.waits ? t("motherWaits") : t("motherGone");
};

const motherPanel = (
  task: WithTask | null | undefined,
  names: boolean,
  onSee: (id: string) => void,
  onPick: (at: HTMLElement) => void,
  onLetGo: () => void,
  onBack?: () => void,
  onAgree?: () => void,
): Panel | null => {
  if (!task && !names) return null;
  const changes = names && (!task || task.open || task.waits);
  const naming = changes
    ? [{ key: "name", label: task ? t("motherChange") : t("motherName"), onPick }]
    : [];
  if (!task) {
    return {
      kind: "held",
      key: "mother",
      label: t("motherTask"),
      gist: t("motherNone"),
      acts: naming,
    };
  }
  return {
    kind: "held",
    key: "mother",
    label: t("motherTask"),
    gist: task.title,
    tone: task.waits ? "warn" : undefined,
    said: [motherSaid(task)],
    acts: [
      { key: "see", label: t("motherSee"), main: true, onPick: () => onSee(task.id) },
      ...naming,
      ...(changes ? [{ key: "letGo", label: t("motherLetGo"), onPick: onLetGo }] : []),
      // Closed, the editor no longer writes the line away, so Tisty takes it out itself.
      ...(onBack && !task.open ? [{ key: "back", label: t("backToLibrary"), onPick: onBack }] : []),
      ...(onAgree && task.waits
        ? [{ key: "agree", label: t("motherAgree"), onPick: onAgree }]
        : []),
    ],
  };
};

const leafOf = (one: Filed, paper: string, onPage?: (doc: Filed) => void): Leaf => ({
  key: one.id,
  title: one.title,
  current: one.file === paper,
  away: one.away,
  archived: one.archived,
  flagged: Boolean(one.flagged),
  onPick: () => onPage?.(one),
});

const editedOf = ({ by, editors }: NonNullable<DocFacts["edited"]>) => ({
  label: fill("editedPrints", by.name ? shown(by) : t("parcelNameless"), by.print ?? ""),
  note: t("editedPrintsWhy"),
  rows: editors.map((one) => [shown(one), one.print ?? ""] as const),
});

// Read once per version of the text and its facts: the column is drawn again far more often than either changes.
const useFacts = (props: Props, facts: DocFacts | null): Facts => {
  const minute = useMinute();
  const { body, tags, heads } = props;
  const onFront = heads.find((one) => one.level === 0)?.go;
  const read = useMemo(() => {
    const times = often(body);
    const holds = holdsOf(body, facts).join(" · ");
    return {
      body,
      author: facts?.author ?? undefined,
      born: facts?.born ?? undefined,
      editor: facts?.editor ?? undefined,
      edited: facts?.edited ? editedOf(facts.edited) : undefined,
      weighs: facts ? weigh(facts.bytes) : undefined,
      holds: holds || undefined,
      fields: fields(body),
      overgrown: overgrown(body),
      onFront,
      tags: tags.map((name) => ({ name, times: times.get(name) ?? 0 })),
    };
  }, [body, facts, tags, onFront]);
  return useMemo(
    () => ({
      ...read,
      made: facts ? dated(facts.made, minute) : undefined,
      wrote: facts ? dated(facts.wrote, minute) : undefined,
    }),
    [read, facts, minute],
  );
};

export default function Beside(props: Props) {
  const { shape, paper, kept, pages, up, trail = [] } = props;
  const railed = shape === "rail";
  const heads = useSettled(props.heads, paper);
  const body = useSettled(props.body, paper);
  const [facts, setFacts] = useState<DocFacts | null>(null);
  const citing = useCited(paper);
  const [out, setOut] = useState<{ x: number; y: number } | null>(null);
  const [unlike, setUnlike] = useState<string | undefined>(undefined);
  const readings = useRef(0);
  const [mothers, setMothers] = useState<{ x: number; y: number; offered: Mother[] } | null>(null);
  // Pressing the button closes the open menu as a press outside it; the click that follows must not open it again.
  const shutAt = useRef(0);

  useEffect(() => {
    let gone = false;
    docFacts(paper)
      .then((now) => {
        if (!gone) setFacts(now);
      })
      .catch(() => {});
    return () => {
      gone = true;
    };
  }, [paper, kept]);

  const details = useFacts({ ...props, body, heads }, facts);
  const shared = useSharedRow(
    brainstormIn(body) ? undefined : props.doc,
    props.onError,
    props.onKeep,
  );
  const ways: Choice[] = [
    ...waysOut(false, props.making),
    { key: "copy", icon: "⧉", label: t("copyPlain"), apart: true, onPick: props.onCopy },
    {
      key: "link",
      icon: "↗",
      label: t("copyLink"),
      onPick: () => void asLink(paper).catch((problem) => props.onError?.(problem)),
    },
    { key: "save", icon: "⇩", label: t("saveAsMarkdown"), onPick: props.onTakeOut },
  ];
  const sheets = props.sheets ?? false;
  // The column is drawn again only when what it shows changes, so its presses ask for the window's latest.
  const latest = useRef(props);
  latest.current = props;
  const canSheets = props.onSheets !== undefined;
  const canTurn = props.onLandscape !== undefined;
  const canDesign = props.onDesign !== undefined;
  const canMeasure = props.onMeasure !== undefined;
  const lastOwn = useRef<Design | null>(null);
  const ofPaper = useRef(props.paper);
  if (ofPaper.current !== props.paper) {
    ofPaper.current = props.paper;
    lastOwn.current = null;
  }
  const picksOwn = canDesign && props.design !== undefined && isOwn(props.design);
  if (picksOwn && props.design) lastOwn.current = props.design;
  useEffect(() => {
    if (picksOwn) for (const font of Object.keys(FONTS)) void fontLaid(document, font);
  }, [picksOwn]);
  const hasEarlier = props.onEarlier !== undefined;
  // Arrays a render makes anew are compared by what they say, or every key pressed would draw the column again.
  const trailSaid = trail.map((one) => `${one.id}:${one.name}`).join("|");
  const pagesSaid = pages.map((one) => `${one.id}:${one.file}:${one.title}`).join("|");
  const tonguesSaid = (props.tongues ?? []).map((one) => `${one.id}:${one.lang}`).join("|");
  const motherSaidAll = [
    props.withTask ? JSON.stringify(props.withTask) : "",
    props.namesTask && props.onMother ? "names" : "",
  ].join("|");
  // biome-ignore lint/correctness/useExhaustiveDependencies: the presses read the window's latest through `latest`, and arrays by what they say
  const panels = useMemo((): Record<Part, Panel[]> => {
    const titled: Panel = {
      kind: "title",
      title: props.title || t("untitledDoc"),
      under: props.under,
      trail: [
        { key: "all", label: t("everyPaper"), onPick: () => latest.current.onFolder?.(null) },
        ...trail.map((one) => ({
          key: one.id,
          label: folderShown(one, trail),
          onPick: () => latest.current.onFolder?.(one.id),
        })),
      ],
      tongues: (props.tongues ?? []).map((one) => ({
        key: one.id,
        label: tongueName(one.lang ?? ""),
        lang: one.lang ?? "",
        on: one.file === paper || one.id === up?.id,
        away: one.away,
        onPick: () => latest.current.onTongue?.(one),
      })),
      // The rail has no foot to hold it, so there it stays beside the title.
      onApart: railed ? () => latest.current.onApart() : undefined,
    };
    const cited = citedPanel(citing, (one) => latest.current.onCited?.(one));
    const facts: Panel = { kind: "details", facts: details, open: shape !== "whole" };
    const mother = motherPanel(
      props.withTask,
      Boolean(props.namesTask && props.onMother),
      (id) => latest.current.onTask?.(id),
      (at) => {
        const box = at.getBoundingClientRect();
        mothersOffered(paper)
          .then((offered) => setMothers({ x: box.left, y: box.bottom + 4, offered }))
          .catch((problem) => latest.current.onError?.(problem));
      },
      () => latest.current.onMother?.(null),
      props.onBack && (() => latest.current.onBack?.()),
      props.onAgree && (() => latest.current.onAgree?.()),
    );
    return {
      index: [
        titled,
        {
          kind: "index",
          heads,
          book: {
            up: up && { title: up.title, onPick: () => latest.current.onPage?.(up) },
            said: held(pages.length),
            pages: pages.map((one) => leafOf(one, paper, (doc) => latest.current.onPage?.(doc))),
          },
        },
      ],
      design: [
        {
          kind: "paper",
          leaf: props.leaf,
          onLeaf: (one) => latest.current.onLeaf(one),
          sheets: canSheets
            ? { on: sheets, onTurn: (on) => latest.current.onSheets?.(on) }
            : undefined,
          landscape:
            sheets && canTurn
              ? {
                  on: props.landscape ?? false,
                  onTurn: (turned) => latest.current.onLandscape?.(turned),
                }
              : undefined,
          measure: canMeasure
            ? {
                label: t("measure"),
                all: MEASURES.map((one) => ({
                  key: one,
                  label: t(MEASURE_WORDS[one]),
                  on: one === props.measure,
                })),
                waiting: sheets ? t("measureNeedsNoSheets") : undefined,
                onPick: (one) => latest.current.onMeasure?.(one as Measure),
              }
            : undefined,
          design: canDesign
            ? {
                ...designing(props.design ?? "tisty", lastOwn.current, (one) =>
                  latest.current.onDesign?.(one),
                ),
                label: t("sideColor"),
              }
            : undefined,
        },
      ],
      links: [...(mother ? [mother] : []), ...cited],
      facts: [facts, ...(hasEarlier ? [earlierPanel(() => latest.current.onEarlier?.())] : [])],
      shared: shared.panel ? [shared.panel] : [],
    };
  }, [
    props.title,
    props.under,
    trailSaid,
    props.leaf,
    canSheets,
    canTurn,
    sheets,
    props.landscape,
    canDesign,
    props.design,
    canMeasure,
    props.measure,
    heads,
    up?.id,
    up?.title,
    pagesSaid,
    tonguesSaid,
    paper,
    details,
    shape,
    citing,
    hasEarlier,
    shared.panel,
    motherSaidAll,
  ]);

  const exported = (at: HTMLElement) => {
    if (performance.now() - shutAt.current < REOPENS) return;
    const box = at.getBoundingClientRect();
    setOut((was) => (was ? null : { x: box.right - 230, y: box.bottom + 4 }));
    // What will not leave as it is seen is said before anything leaves, under the ways out; only the last reading speaks.
    setUnlike(undefined);
    readings.current += 1;
    const reading = readings.current;
    const asked = latest.current.bodies?.() ?? Promise.resolve([latest.current.body]);
    void asked
      .then((all) => {
        if (reading === readings.current) setUnlike(all ? unlikeSaid(all) : undefined);
      })
      .catch(() => {});
  };

  const drawn = (key: string, shown: readonly Panel[]) => (
    <SidePanels key={`${paper} ${key}`} panels={shown} />
  );
  const index: SideGroup = {
    key: "index",
    label: t("outline"),
    glyph: "contents",
    body: drawn("index", panels.index),
  };
  const design: SideGroup = {
    key: "design",
    label: t("designIs"),
    glyph: "tune",
    hint: [t("leafIs"), canMeasure && t("measure"), canDesign && t("sideColor")]
      .filter(Boolean)
      .join(" · "),
    folds: true,
    body: drawn("design", panels.design),
  };
  const factsOf = (shown: readonly Panel[]): SideGroup => ({
    key: "facts",
    label: t("sideFacts"),
    glyph: "info",
    hint: [t("besideDetails"), hasEarlier && t("earlierTitle")].filter(Boolean).join(" · "),
    body: drawn("facts", shown),
  });
  const links: SideGroup = {
    key: "links",
    label: t("sideLinks"),
    glyph: "link",
    hint: [panels.links.length > 1 && t("motherTask"), t("citedBy")].filter(Boolean).join(" · "),
    body: drawn("links", panels.links),
  };
  const share: SideGroup = {
    key: "share",
    label: t("sideShare"),
    glyph: "share",
    body: drawn("share", panels.shared),
  };
  const groups = railed
    ? [
        index,
        design,
        ...(panels.links.length ? [links] : []),
        factsOf(panels.facts),
        ...(panels.shared.length ? [share] : []),
      ]
    : [index, design, factsOf([...panels.links, ...panels.facts, ...panels.shared])];
  const acts: SideAct[] = [
    {
      key: "export",
      label: t("exportIt"),
      glyph: "download",
      hint: t(props.making ? "makingPdf" : "exportIt"),
      opensMenu: true,
      busy: props.making,
      onPick: exported,
    },
    ...(railed
      ? []
      : [
          {
            key: "apart",
            label: t("sideApart"),
            glyph: "window",
            hint: t("viewDocApart"),
            onPick: () => props.onApart(),
          },
        ]),
  ];

  return (
    <SideFrame
      shape={shape}
      label={t("aboutPaper")}
      className="flex @max-[820px]:top-[76px]"
      groups={groups}
      acts={acts}
      ofPaper
      over={props.over}
    >
      {shared.asking && props.doc && (
        <ShareWay
          doc={props.doc}
          title={props.title || t("untitledDoc")}
          termsOnly={shared.termsOnly}
          onTermsAccepted={shared.onTermsAccepted}
          onShared={shared.onShared}
          onClose={shared.onClosed}
          onError={props.onError}
        />
      )}
      {shared.reviewing && props.doc && (
        <LanguageReview
          doc={props.doc}
          word={shared.reviewing}
          onDone={shared.onReviewed}
          onClose={shared.onReviewClosed}
          onError={props.onError}
        />
      )}
      {mothers && (
        <Menu
          at={{ x: mothers.x, y: mothers.y }}
          label={t("motherTask")}
          find={t("motherFind")}
          none={() => t("motherNoMatch")}
          tallest={320}
          foot={mothers.offered.some((one) => one.holds) ? t("motherHoldsFoot") : undefined}
          choices={mothers.offered.map((one) => ({
            key: one.id,
            label: one.title,
            icon: one.holds ? "▤" : undefined,
            hint: one.holds ? fill("motherHolds", one.holds) : undefined,
            onPick: () => latest.current.onMother?.(one.id),
          }))}
          onClose={() => setMothers(null)}
        />
      )}
      {out && (
        <Menu
          at={out}
          choices={ways}
          label={t("exportIt")}
          foot={unlike}
          onClose={() => {
            shutAt.current = performance.now();
            setOut(null);
          }}
        />
      )}
    </SideFrame>
  );
}
