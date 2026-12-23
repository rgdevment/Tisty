import { useId, useState } from "react";
import { t } from "../locales";
import { saidPlainly } from "../refusal";
import { skillNameFits, skillNew, type Whom } from "../skillMaking";
import Modal from "./Modal";
import OpenedBy from "./OpenedBy";
import SkillWhom from "./SkillWhom";

const field = "w-full rounded-md border border-line bg-bg px-2 py-1 text-[13px]";
const label = "mt-3 block text-[12.5px] font-medium";

interface Props {
  here: boolean;
  given?: { readonly name?: string; readonly about?: string; readonly to?: Whom };
  // The plugin that opened it, and whether the person has had time to see it.
  by?: string;
  ready?: boolean;
  make?: (
    name: string,
    about: string,
    whom: Whom,
    here: boolean,
  ) => Promise<{ id: string; title: string }>;
  onMade: (doc: { id: string; title: string }) => void;
  onClose: () => void;
}

export default function SkillNew({
  here,
  given,
  by,
  ready = true,
  make: made = skillNew,
  onMade,
  onClose,
}: Readonly<Props>) {
  const ids = useId();
  const [name, setName] = useState(given?.name ?? "");
  const [about, setAbout] = useState(given?.about ?? "");
  const [whom, setWhom] = useState<Whom>(given?.to ?? "global");
  const [trouble, setTrouble] = useState<string | null>(null);
  const fits = skillNameFits(name) && about.trim() !== "";
  const make = () =>
    made(name, about.trim(), whom, here)
      .then(onMade)
      .catch((problem) => setTrouble(saidPlainly(problem)));
  return (
    <Modal title={t("skillNew")} wide uncalled={by !== undefined} onClose={onClose}>
      {by !== undefined && <OpenedBy name={by} />}
      <p className="text-[13px] leading-relaxed text-soft">
        {t(here ? "skillNewHere" : "skillNewAll")}
      </p>
      <label htmlFor={`${ids}-name`} className={label}>
        {t("skillName")}
      </label>
      <input
        id={`${ids}-name`}
        value={name}
        onChange={(e) => setName(e.target.value.toLowerCase())}
        className={`mt-1 ${field}`}
      />
      <p
        className={`mt-1 text-[11.5px] ${name && !skillNameFits(name) ? "text-urgent" : "text-soft"}`}
      >
        {t("skillNameHint")}
      </p>
      <label htmlFor={`${ids}-about`} className={label}>
        {t("skillAbout")}
      </label>
      <input
        id={`${ids}-about`}
        value={about}
        onChange={(e) => setAbout(e.target.value)}
        className={`mt-1 ${field}`}
      />
      <p className="mt-1 text-[11.5px] text-soft">{t("skillAboutHint")}</p>
      {given?.about && (
        <p data-about className="mt-1 text-[12.5px] text-ink [overflow-wrap:anywhere]">
          {about}
        </p>
      )}
      <SkillWhom
        name={skillNameFits(name) ? name : "skill"}
        from={null}
        whom={whom}
        onWhom={setWhom}
      />
      {trouble && <p className="mt-2 text-[12.5px] text-urgent">{trouble}</p>}
      <div className="mt-4 flex justify-end gap-2">
        <button
          type="button"
          onClick={onClose}
          className="rounded-md border border-line px-2.5 py-1 text-[12.5px] text-soft"
        >
          {t("cancel")}
        </button>
        <button
          type="button"
          disabled={!fits || !ready}
          onClick={make}
          className="rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg disabled:bg-hair disabled:text-soft"
        >
          {t("skillMake")}
        </button>
      </div>
    </Modal>
  );
}
