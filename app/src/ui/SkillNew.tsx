import { useId, useState } from "react";
import { t } from "../locales";
import { saidPlainly } from "../refusal";
import { skillNameFits, skillNew, type Whom } from "../skillMaking";
import Modal from "./Modal";
import SkillWhom from "./SkillWhom";

const field = "w-full rounded-md border border-line bg-bg px-2 py-1 text-[13px]";
const label = "mt-3 block text-[12.5px] font-medium";

interface Props {
  here: boolean;
  onMade: (doc: { id: string; title: string }) => void;
  onClose: () => void;
}

export default function SkillNew({ here, onMade, onClose }: Readonly<Props>) {
  const ids = useId();
  const [name, setName] = useState("");
  const [about, setAbout] = useState("");
  const [whom, setWhom] = useState<Whom>("global");
  const [trouble, setTrouble] = useState<string | null>(null);
  const fits = skillNameFits(name) && about.trim() !== "";
  const make = () =>
    skillNew(name, about.trim(), whom, here)
      .then(onMade)
      .catch((problem) => setTrouble(saidPlainly(problem)));
  return (
    <Modal title={t("skillNew")} wide onClose={onClose}>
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
          disabled={!fits}
          onClick={make}
          className="rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg disabled:bg-hair disabled:text-soft"
        >
          {t("skillMake")}
        </button>
      </div>
    </Modal>
  );
}
