import type { Theme } from "../core";
import { PLUGINS } from "../featureFlags";
import { t, type Word } from "../locales";
import { useHosted } from "../plugins/host";
import { themedOf, useThemeChosen } from "../plugins/theming";
import { saidPlainly } from "../refusal";
import {
  chooseLook,
  chooseRightBar,
  chooseTone,
  chooseTranslucent,
  LOOKS,
  OFFERED,
  RIGHT_BARS,
  type RightBar,
  TONES,
  type Tone,
  toneOf,
  useDress,
  type WindowLook,
} from "../windowLook";
import type { Word as Said } from "./Card";
import { Note } from "./RowNotes";
import { Knob, Line } from "./Rows";
import { Swatches } from "./Swatches";

const LOOK_NAMES: Record<WindowLook, Word> = {
  harmony: "lookHarmony",
  serene: "lookSerene",
  symmetry: "lookSymmetry",
};
const TONE_NAMES: Record<Tone, Word> = {
  cool: "windowToneCool",
  neutral: "windowToneNeutral",
  warm: "windowToneWarm",
};
const BAR_NAMES: Record<RightBar, Word> = {
  tabs: "rightBarTabs",
  whole: "rightBarWhole",
  rail: "rightBarRail",
};
const SHADES = [
  ["", "lookTheirs"],
  ["light", "lookLight"],
  ["dark", "lookDark"],
] as const;

const ringed =
  "group-has-checked:outline-2 group-has-checked:outline-offset-1 group-has-checked:outline-accent";

const Window = (told: { "data-shade"?: string; "data-mini"?: WindowLook }) => (
  <span
    aria-hidden="true"
    {...told}
    className={`mini-window relative block h-12 w-[74px] overflow-hidden rounded-md ${ringed}`}
  >
    <i />
    <i />
    <i />
    <i />
  </span>
);

export function ShadeChoice({
  theme,
  disabled,
  onChoose,
}: {
  theme?: Theme;
  disabled: boolean;
  onChoose: (theme?: Theme) => void;
}) {
  return (
    <Swatches
      label={t("look")}
      name="window-shade"
      chosen={theme ?? ""}
      disabled={disabled}
      onChoose={(value) => onChoose(value || undefined)}
      swatches={SHADES.map(([value, name]) => ({
        value,
        name: t(name),
        drawn: <Window data-shade={value || "computer"} />,
      }))}
    />
  );
}

const usePluginColours = (): boolean => {
  const { plugins } = useHosted();
  const chosen = useThemeChosen();
  return PLUGINS && themedOf(plugins).some((one) => one.id === chosen);
};

export default function LookOptions({ fail }: { readonly fail: (word?: Said) => void }) {
  const dress = useDress();
  const ruled = usePluginColours();
  return (
    <>
      <Line row="windowLook" why={t("windowLookWhy")} which="look" quiet hushed>
        <Swatches
          label={t("windowLook")}
          name="window-look"
          chosen={dress.look}
          onChoose={chooseLook}
          swatches={LOOKS.map((value) => ({
            value,
            name: t(LOOK_NAMES[value]),
            drawn: <Window data-mini={value} />,
          }))}
        />
      </Line>
      <Line
        row="windowTone"
        why={t("windowToneWhy")}
        which="look"
        quiet
        hushed
        note={ruled && <Note kind="sys">{t("windowToneRuled")}</Note>}
      >
        <Swatches
          label={t("windowTone")}
          name="window-tone"
          chosen={toneOf(dress)}
          disabled={ruled}
          onChoose={chooseTone}
          swatches={TONES.map((value) => ({
            value,
            name: t(TONE_NAMES[value]),
            drawn: (
              <span
                aria-hidden="true"
                data-swatch={value}
                className={`block size-[26px] rounded-full ${ringed}`}
              />
            ),
          }))}
        />
      </Line>
      {OFFERED.rightBar && (
        <Line row="rightBar" why={t("rightBarWhy")} which="look" quiet hushed>
          <select
            aria-label={t("rightBar")}
            value={dress.rightBar}
            onChange={(e) => chooseRightBar(e.target.value as RightBar)}
            className="rounded-[10px] border border-line bg-bg px-2 py-1 text-[12.5px]"
          >
            {RIGHT_BARS.map((one) => (
              <option key={one} value={one}>
                {t(BAR_NAMES[one])}
              </option>
            ))}
          </select>
        </Line>
      )}
      {OFFERED.translucent && (
        <Line row="translucent" why={t("translucentWhy")} which="look" quiet hushed>
          <Knob
            on={dress.translucent}
            label={t("translucent")}
            onPress={() =>
              void chooseTranslucent(!dress.translucent).catch((e) =>
                fail({ card: "look", text: saidPlainly(e) }),
              )
            }
          />
        </Line>
      )}
    </>
  );
}
