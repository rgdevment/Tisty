import { useEffect, useState } from "react";
import { typesTold } from "../anyDocumentType";
import {
  documentTypeDecide,
  documentTypes,
  INDICES,
  type Index,
  type Rules,
  type DocumentTypes as Told,
  type TypeRow,
} from "../api/documentTypes";
import { fixedDay } from "../format";
import { fill, inTongue, t, type Word } from "../locales";
import { saidPlainly } from "../refusal";
import type { Word as Heard, Run } from "./Card";
import Modal from "./Modal";
import PluginSheets from "./PluginSheets";
import Plugins from "./Plugins";
import { Note } from "./RowNotes";
import { mild, strong } from "./Rows";
import SettingsBand from "./SettingsBand";
import { held as isHeld, type Working } from "./working";

type Single = "agents" | "share" | "plugins";

const ASKED: Record<Single, Word> = {
  agents: "docTypeAgents",
  share: "docTypeShare",
  plugins: "docTypePlugins",
};

const ANSWERS: { [axis in Single]: [Rules[axis], Word][] } = {
  agents: [
    ["closed", "docTypeAgentsClosed"],
    ["ask", "docTypeAgentsAsk"],
    ["open", "docTypeAgentsOpen"],
  ],
  share: [
    ["never", "docTypeShareNever"],
    ["yes", "docTypeShareYes"],
  ],
  plugins: [
    ["hidden", "docTypePluginsHidden"],
    ["own", "docTypePluginsOwn"],
    ["visible", "docTypePluginsVisible"],
  ],
};

const COUNTED: Record<Index, Word> = {
  brain: "docTypeBrain",
  alike: "docTypeAlike",
  review: "docTypeReview",
  forgotten: "docTypeForgotten",
};

const NOTED: [boolean, Word][] = [
  [false, "docTypeNotesNo"],
  [true, "docTypeNotesYes"],
];

const barred = (told: Told): string | null => {
  if (told.from) return fill("docTypesFrom", fixedDay(told.from));
  if (told.behind.length > 0)
    return fill("docTypesBehind", told.behind.map((one) => `«${one}»`).join(", "));
  return null;
};

const SUMMED: { [axis in Single]: Record<Rules[axis], Word> } = {
  agents: {
    closed: "docTypeSumAgentsClosed",
    ask: "docTypeSumAgentsAsk",
    open: "docTypeSumAgentsOpen",
  },
  share: { never: "docTypeSumShareNever", yes: "docTypeSumShareYes" },
  plugins: {
    hidden: "docTypeSumPluginsHidden",
    own: "docTypeSumPluginsOwn",
    visible: "docTypeSumPluginsVisible",
  },
};

const summed = ({ agents, share, plugins }: Rules): string =>
  [SUMMED.agents[agents], SUMMED.share[share], SUMMED.plugins[plugins]]
    .map((one) => t(one))
    .join(" · ");

// A plugin's own title for the type, in the spoken language first; the kind always under it, so no title passes for another type.
export const titleOf = (row: TypeRow): string | null => inTongue(row.titles) ?? row.title;

const spoken = (row: TypeRow): string => {
  const title = titleOf(row);
  return title ? `${title} (${row.kind})` : row.kind;
};

function Named({ row }: { row: TypeRow }) {
  const title = titleOf(row);
  if (!title) return <span className="block break-all font-mono text-[12.5px]">{row.kind}</span>;
  return (
    <>
      <span className="block break-words font-semibold">{title}</span>
      <span className="block break-all font-mono text-[10.5px] text-faint">{row.kind}</span>
    </>
  );
}

interface Props {
  busy: Working;
  quietly: Run;
  fail: (word?: Heard) => void;
  /** Grows when a plugin came, went or changed, since the types it declares do too. */
  turn?: number;
}

interface PageProps extends Props {
  tell: (word?: Heard) => void;
}

/// The plugins and, under them, the types they declare, read again after anything done to a plugin.
export function PluginsPage({ tell, fail, busy, quietly }: PageProps) {
  const [turn, setTurn] = useState(0);
  return (
    <>
      <Plugins
        tell={(word) => {
          tell(word);
          setTurn((was) => was + 1);
        }}
        fail={fail}
      />
      <PluginSheets fail={fail} />
      <DocumentTypes busy={busy} quietly={quietly} fail={fail} turn={turn} />
    </>
  );
}

export default function DocumentTypes({ busy, quietly, fail, turn }: Props) {
  const [told, setTold] = useState<Told | null>(null);
  const [unread, setUnread] = useState(false);
  const [deciding, setDeciding] = useState<TypeRow | null>(null);
  useEffect(() => {
    documentTypes()
      .then((all) => {
        setTold(typesTold(all));
        setUnread(false);
      })
      .catch((e: unknown) => {
        setUnread(true);
        fail({ card: "docTypes", text: saidPlainly(e) });
      });
  }, [fail, turn]);
  const why = told?.types.length ? barred(told) : null;
  const held = isHeld(busy, "docTypes");
  if (!told?.types.length && !unread) return null;
  return (
    <SettingsBand row="docTypes" which="docTypes">
      <p className="mb-2 text-[12.5px] leading-snug text-faint">{t("docTypesWhy")}</p>
      {why && (
        <div className="mb-3">
          <Note kind="dep">{why}</Note>
        </div>
      )}
      <ul className="border-t border-hair empty:hidden">
        {told?.types.map((row) => (
          <li
            key={row.kind}
            data-kind={row.kind}
            className="flex items-center gap-4 border-b border-hair py-2.5"
          >
            <span className="min-w-0 flex-1 text-[12.5px] leading-snug">
              <Named row={row} />
              <span className={row.plugin ? "block text-faint" : "block text-hue-amber"}>
                {row.plugin ? fill("docTypeOf", row.plugin) : t("docTypeAway")}
              </span>
              <span className="block text-soft">
                {row.decided ? summed(row.rules) : t("docTypeCommon")}
              </span>
            </span>
            <button
              type="button"
              onClick={() => setDeciding(row)}
              disabled={held || why !== null}
              aria-label={`${t(row.decided ? "docTypeChange" : "docTypeDecide")} ${spoken(row)}`}
              className={`shrink-0 ${mild}`}
            >
              {t(row.decided ? "docTypeChange" : "docTypeDecide")}
            </button>
          </li>
        ))}
      </ul>
      {deciding && (
        <Deciding
          row={deciding}
          onClose={() => setDeciding(null)}
          onDecide={(rules) => {
            setDeciding(null);
            quietly("docTypes", () => documentTypeDecide(deciding.kind, rules), setTold);
          }}
        />
      )}
    </SettingsBand>
  );
}

interface DecidingProps {
  row: TypeRow;
  onClose: () => void;
  onDecide: (rules: Rules) => void;
}

function Deciding({ row, onClose, onDecide }: DecidingProps) {
  const [rules, setRules] = useState<Rules>(row.rules);
  const proposed = row.proposed ?? {};
  const single = <A extends Single>(axis: A) => (
    <Group asked={ASKED[axis]}>
      {ANSWERS[axis].map(([value, word]) => (
        <Choice
          key={value}
          type="radio"
          name={`doc-type-${axis}`}
          label={t(word)}
          on={rules[axis] === value}
          proposed={proposed[axis] === value}
          onTurn={() => setRules({ ...rules, [axis]: value })}
        />
      ))}
    </Group>
  );
  const turned = (one: Index): Index[] =>
    INDICES.filter((index) => (index === one) !== rules.indices.includes(index));
  return (
    <Modal title={t("docTypeTitle")} wide onClose={onClose}>
      <p className="text-[12.5px] leading-snug">
        <Named row={row} />
      </p>
      <p className="mt-1 text-[12.5px] leading-snug text-soft">{t("docTypeTitleWhy")}</p>
      {row.proposed && Object.keys(row.proposed).length > 0 && (
        <button
          type="button"
          onClick={() => setRules({ ...rules, ...row.proposed })}
          className={`mt-2 ${mild}`}
        >
          {t("docTypeUse")}
        </button>
      )}
      {single("agents")}
      {single("share")}
      {single("plugins")}
      <Group asked="docTypeIndices">
        {INDICES.map((one) => (
          <Choice
            key={one}
            type="checkbox"
            label={t(COUNTED[one])}
            on={rules.indices.includes(one)}
            proposed={proposed.indices?.includes(one) ?? false}
            onTurn={() => setRules({ ...rules, indices: turned(one) })}
          />
        ))}
      </Group>
      <Group asked="docTypeNotes">
        {NOTED.map(([value, word]) => (
          <Choice
            key={word}
            type="radio"
            name="doc-type-notes"
            label={t(word)}
            on={rules.notes === value}
            proposed={proposed.notes === value}
            onTurn={() => setRules({ ...rules, notes: value })}
          />
        ))}
      </Group>
      <div className="mt-5 flex justify-end gap-2">
        <button type="button" onClick={onClose} className={mild}>
          {t("cancel")}
        </button>
        <button type="button" onClick={() => onDecide(rules)} className={strong}>
          {t("docTypeKeep")}
        </button>
      </div>
    </Modal>
  );
}

function Group({ asked, children }: { asked: Word; children: React.ReactNode }) {
  return (
    <fieldset className="mt-4 flex flex-col gap-1 text-[13px]">
      <legend className="mb-1 text-[12.5px] font-semibold text-soft">{t(asked)}</legend>
      {children}
    </fieldset>
  );
}

interface ChoiceProps {
  type: "radio" | "checkbox";
  name?: string;
  label: string;
  on: boolean;
  proposed: boolean;
  onTurn: () => void;
}

function Choice({ type, name, label, on, proposed, onTurn }: ChoiceProps) {
  return (
    <label className="flex items-center gap-2">
      <input type={type} name={name} checked={on} onChange={onTurn} />
      {label}
      {proposed && (
        <span className="rounded-md border border-hair px-1.5 text-[11.5px] text-faint">
          {t("docTypeProposed")}
        </span>
      )}
    </label>
  );
}
