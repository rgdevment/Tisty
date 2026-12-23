import { useMaterialHere } from "../backing";
import { t } from "../locales";
import { chooseTranslucent, letsThrough, useDress } from "../windowLook";
import type { Run, Word } from "./Card";
import { usePluginColours } from "./LookOptions";
import { Note } from "./RowNotes";
import { Knob, Line } from "./Rows";
import { held, type Working } from "./working";

interface Props {
  busy: Working;
  run: Run;
  tell: (word?: Word) => void;
}

export default function Translucent({ busy, run, tell }: Props) {
  const { look, translucent } = useDress();
  const ruled = usePluginColours();
  const here = useMaterialHere();
  if (!here || !letsThrough(look)) return null;
  return (
    <Line
      row="translucent"
      why={t("translucentWhy")}
      which="translucent"
      note={ruled && <Note kind="sys">{t("translucentRuled")}</Note>}
    >
      <Knob
        on={translucent}
        label={t("translucent")}
        disabled={ruled || held(busy, "translucent")}
        onPress={() =>
          run("translucent", chooseTranslucent(!translucent), () =>
            tell({ card: "translucent", text: t("settingsKept") }),
          )
        }
      />
    </Line>
  );
}
