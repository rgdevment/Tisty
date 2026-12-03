import { useId, useState } from "react";
import { fill, t } from "../locales";
import { headerFits, type SkillHeader } from "../skillFront";
import { skillNameFits } from "../skillMaking";
import Modal from "./Modal";

const field = "w-full rounded-md border border-line bg-bg px-2 py-1 text-[13px]";
const label = "mt-3 block text-[12.5px] font-medium";

export default function SkillHeadAsk({
  title,
  folder,
  header,
  onKeep,
  onClose,
}: Readonly<{
  title: string;
  folder: string;
  header: SkillHeader;
  onKeep: (header: SkillHeader) => void;
  onClose: () => void;
}>) {
  const ids = useId();
  const [name, setName] = useState(header.name || folder);
  const [about, setAbout] = useState(header.description);
  const asked = { name, description: about.trim() };
  const fits = headerFits(asked);
  return (
    <Modal title={`${t("skillHead")} · ${title}`} wide onClose={onClose}>
      <p className="text-[13px] leading-relaxed text-soft">{t("skillHeadSaid")}</p>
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
      {name !== folder && (
        <p className="mt-1 text-[11.5px] text-hue-amber">{fill("skillHeadFolder", folder)}</p>
      )}
      <label htmlFor={`${ids}-about`} className={label}>
        {t("skillAbout")}
      </label>
      <textarea
        id={`${ids}-about`}
        value={about}
        rows={3}
        onChange={(e) => setAbout(e.target.value)}
        className={`mt-1 ${field}`}
      />
      <p className="mt-1 text-[11.5px] text-soft">{t("skillAboutHint")}</p>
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
          onClick={() => onKeep(asked)}
          className="rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg disabled:bg-hair disabled:text-soft"
        >
          {t("skillHeadKeep")}
        </button>
      </div>
    </Modal>
  );
}
