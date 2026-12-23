import type { ReactNode } from "react";
import { t } from "../locales";
import { ROWS, type RowId, settingAt } from "../settingsRows";
import type { Which } from "./Card";
import { Feedback, Heeded } from "./RowNotes";
import { Band } from "./Rows";

interface Props {
  readonly row: RowId;
  readonly which: Which;
  readonly children: ReactNode;
}

export default function SettingsBand({ row, which, children }: Props) {
  return (
    <section {...settingAt(row)}>
      <Band label={t(ROWS[row].title)} />
      {children}
      <Heeded row={row} />
      <Feedback which={which} />
    </section>
  );
}
