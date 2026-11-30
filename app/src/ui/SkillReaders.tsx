import { fill, t } from "../locales";
import { letReader, type SkillReader, useSkillReaders } from "../skillReaders";

interface Props {
  depth: number;
  step: number;
}

function Asking({ one, said }: Readonly<{ one: SkillReader; said: (all: SkillReader[]) => void }>) {
  const answer = (yes: boolean) => {
    letReader(one.id, yes)
      .then(said)
      .catch(() => undefined);
  };
  return (
    <div
      role="status"
      className="flex flex-col gap-1.5 rounded-[10px] border border-hue-amber/40 bg-sheet px-3 py-2.5"
    >
      <span className="text-[12.5px] leading-relaxed">
        {fill("skillReaderAsk", one.named, one.folder)}
      </span>
      {one.clashes.length > 0 && (
        <span className="text-[11.5px] leading-relaxed text-soft">
          {fill("skillReaderClashes", one.clashes.join(", "))}
        </span>
      )}
      <span className="mt-0.5 flex items-center gap-2">
        <button
          type="button"
          onClick={() => answer(true)}
          className="rounded-md bg-accent px-3 py-1 text-[12.5px] font-semibold text-bg"
        >
          {t("skillReaderYes")}
        </button>
        <button
          type="button"
          onClick={() => answer(false)}
          className="px-1.5 py-1 text-[12.5px] text-faint hover:text-ink"
        >
          {t("agentsNotNow")}
        </button>
      </span>
    </div>
  );
}

export default function SkillReaders({ depth, step }: Readonly<Props>) {
  const [readers, said] = useSkillReaders();
  const shown = readers.filter((one) => one.said !== "yes");
  if (shown.length === 0) return null;
  return (
    <li
      className="flex flex-col gap-1.5 py-1 pr-2"
      style={{ paddingLeft: `${8 + depth * step}px` }}
    >
      {shown.map((one) =>
        one.said === "unasked" ? (
          <Asking key={one.id} one={one} said={said} />
        ) : (
          <button
            key={one.id}
            type="button"
            onClick={() => {
              letReader(one.id, true)
                .then(said)
                .catch(() => undefined);
            }}
            className="self-start rounded-md px-1.5 py-0.5 text-[11.5px] text-soft hover:bg-hover hover:text-ink"
          >
            {fill("skillReaderLater", one.named)}
          </button>
        ),
      )}
    </li>
  );
}
