import type { Extras } from "../agentsAmiss";
import { type Dot, type Item, type Step, stepsShown, TILE_PAGES, type Tile } from "../attention";
import { fill, perCount, t } from "../locales";
import { pageOf } from "../settingsPages";
import type { Spot } from "../settingsRows";
import { type Exit, recover, recoverStep, skip, skipSteps, stepName } from "../skipped";
import Glyph from "./Glyph";
import { Exits, NoticeList, NoticeRow, quietly, Skipped, useLeaving } from "./NoticeRows";
import { Band } from "./Rows";

interface Props {
  items: Item[] | null;
  skipped: Item[];
  whole: boolean;
  steps: Step[] | null;
  skippedSteps: Step[];
  tiles: Record<string, Tile | null>;
  onLand: (spot: Spot) => void;
  extras?: Extras | null;
  onDeclined?: () => void;
}

const DOT: Record<Dot, string> = {
  ok: "bg-hue-green",
  warn: "bg-hue-amber",
  off: "bg-line",
};

export default function Summary({
  items,
  skipped,
  whole,
  steps,
  skippedSteps,
  tiles,
  onLand,
  extras,
  onDeclined,
}: Props) {
  const first = stepsShown(steps);
  const goneSteps = stepsShown([...(steps ?? []), ...skippedSteps]) ? skippedSteps : [];
  const many = skipped.length + goneSteps.length;
  const { top, told, leave } = useLeaving();
  const skipItem = (item: Item, how: Exit, from: HTMLElement) =>
    leave(from, fill("skippedSaid", item.said), () => skip(item, how));
  const back = (name: string, said: string, from: HTMLElement, act: () => void) =>
    leave(from, fill("skippedBackSaid", said), act, name);
  return (
    <>
      <div ref={top}>
        <p role="status" aria-live="polite" className="sr-only">
          {told}
        </p>
        {first && steps && (
          <Steps
            steps={steps}
            onLand={onLand}
            onSkip={(gone, from) =>
              leave(
                from,
                gone.length === 1
                  ? fill("skippedSaid", gone[0].said)
                  : perCount("skippedMany", gone.length),
                () => skipSteps(gone),
              )
            }
          />
        )}
        {items && items.length > 0 && (
          <>
            <Band label={fill("toAttendMany", String(items.length))} />
            <NoticeList>
              {items.map((one) => (
                <NoticeRow
                  key={one.key}
                  name={one.key}
                  label={`${one.said} · ${one.act}`}
                  act={one.act}
                  onOpen={() => onLand(one.spot)}
                  exit={
                    one.exits && (
                      <Exits
                        exits={one.exits}
                        said={one.said}
                        onExit={(how, from) => skipItem(one, how, from)}
                      />
                    )
                  }
                >
                  <span className="size-[7px] shrink-0 rounded-full bg-hue-amber" />
                  <span className="min-w-0 flex-1 text-[13px]">{one.said}</span>
                </NoticeRow>
              ))}
            </NoticeList>
          </>
        )}
        {items?.length === 0 && !first && (many > 0 || whole) && <Band label={t("toAttend")} />}
        {items?.length === 0 && !first && many === 0 && whole && (
          <p className="flex items-center gap-1.5 text-[11.5px] text-faint">
            <span aria-hidden="true" className="size-[7px] rounded-full bg-hue-green" />
            {t("nothingAsks")}
          </p>
        )}
        {many > 0 && (
          <Skipped
            many={many}
            rows={[
              ...goneSteps.map((one) => ({
                key: stepName(one),
                said: one.said,
                back: (from: HTMLElement) =>
                  back(stepName(one), one.said, from, () => recoverStep(one)),
              })),
              ...skipped.map((one) => ({
                key: one.key,
                said: one.said,
                back: (from: HTMLElement) => back(one.key, one.said, from, () => recover(one)),
              })),
            ]}
          />
        )}
      </div>
      {extras && <Offered extras={extras} onLand={onLand} onDeclined={onDeclined} />}
      <Band label={t("standingBand")} />
      <div className="mt-2.5 grid grid-cols-[repeat(auto-fill,minmax(180px,1fr))] gap-2.5">
        {TILE_PAGES.map((page) => (
          <Tiled key={page} page={page} tile={tiles[page]} onLand={onLand} />
        ))}
      </div>
    </>
  );
}

const extrasSaid = ({ hooks, skills }: Extras) =>
  hooks.length > 0 && skills.length > 0
    ? t("attExtras")
    : t(hooks.length > 0 ? "attExtrasHooks" : "attExtrasSkills");

function Offered({
  extras,
  onLand,
  onDeclined,
}: {
  extras: Extras;
  onLand: (spot: Spot) => void;
  onDeclined?: () => void;
}) {
  return (
    <div className="mt-2.5 flex flex-wrap items-center gap-x-3 gap-y-1 px-3 py-1 text-[12.5px]">
      <span className="min-w-0 flex-1 text-soft">
        {extrasSaid(extras)} <span className="text-faint">· {t("attExtrasWhy")}</span>
      </span>
      <button
        type="button"
        onClick={() => onLand({ page: "agents", shelf: "wired" })}
        className="shrink-0 text-accent hover:underline"
      >
        {t("attSee")}
      </button>
      <button type="button" onClick={onDeclined} className="shrink-0 text-faint hover:text-ink">
        {t("agentsNotNow")}
      </button>
    </div>
  );
}

function Steps({
  steps,
  onLand,
  onSkip,
}: {
  steps: Step[];
  onLand: (spot: Spot) => void;
  onSkip: (gone: Step[], from: HTMLElement) => void;
}) {
  const left = steps.filter((one) => !one.done);
  return (
    <>
      <div className="flex items-baseline justify-between gap-3">
        <Band
          label={fill("firstSteps", String(steps.length - left.length), String(steps.length))}
        />
        <button
          type="button"
          onClick={(e) => onSkip(left, e.currentTarget)}
          className={`mr-3 ${quietly}`}
        >
          {t("skipSteps")}
        </button>
      </div>
      <NoticeList>
        {steps.map((one, at) => (
          <NoticeRow
            key={one.key}
            name={stepName(one)}
            label={`${one.said} · ${one.done ? t("firstDone") : one.why}`}
            act={t("firstGo")}
            onOpen={() => onLand(one.spot)}
            exit={
              !one.done && (
                <Exits exits={["skip"]} said={one.said} onExit={(_, from) => onSkip([one], from)} />
              )
            }
          >
            <span
              className={`grid size-5 shrink-0 place-items-center rounded-full border-[1.5px] text-[10.5px] ${
                one.done ? "border-hue-green text-hue-green" : "border-line text-faint"
              }`}
            >
              {one.done ? "✓" : at + 1}
            </span>
            <span className="min-w-0 flex-1">
              <span
                className={`block text-[13px] font-medium ${one.done ? "text-faint line-through" : ""}`}
              >
                {one.said}
              </span>
              <span className="block text-[12.5px] text-faint">{one.why}</span>
            </span>
          </NoticeRow>
        ))}
      </NoticeList>
    </>
  );
}

function Tiled({
  page,
  tile,
  onLand,
}: {
  page: Tile["page"];
  tile: Tile | null;
  onLand: (spot: Spot) => void;
}) {
  const shown = pageOf(page);
  return (
    <button
      type="button"
      aria-busy={tile === null}
      onClick={() => onLand({ page })}
      className="flex flex-col justify-start rounded-[10px] bg-sheet px-3 py-3 text-left shadow-[var(--look-shade)] hover:bg-hover"
    >
      <span className="flex items-center gap-2 text-[13px] font-semibold">
        <span className="text-soft">
          <Glyph name={shown.icon} />
        </span>
        {t(shown.label)}
      </span>
      <span className="mt-1.5 flex items-center gap-1.5 text-[12.5px]">
        <span
          aria-hidden="true"
          className={`size-[7px] shrink-0 rounded-full ${DOT[tile?.dot ?? "off"]}`}
        />
        <span className={tile ? "" : "text-faint"}>{tile?.head ?? "…"}</span>
      </span>
      <span className="mt-0.5 block min-h-[1lh] text-[11.5px] text-faint">{tile?.detail}</span>
    </button>
  );
}
