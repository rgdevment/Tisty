import type { ReactNode } from "react";
import { t } from "../locales";
import { ROWS, type RowId, settingAt } from "../settingsRows";
import type { Which } from "./Card";
import { Feedback, Heeded } from "./RowNotes";
import { Band } from "./Rows";

interface Props {
  readonly row: RowId;
  readonly which: Which;
  readonly tag?: ReactNode;
  readonly children: ReactNode;
}

export default function SettingsBand({ row, which, tag, children }: Props) {
  return (
    <section {...settingAt(row)}>
      <Band label={t(ROWS[row].title)} tag={tag} />
      {children}
      <Heeded row={row} />
      <Feedback which={which} />
    </section>
  );
}
