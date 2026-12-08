import { save } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { copied, keepReport, type ReportText, report } from "../core";
import { fill, t } from "../locales";
import { saidPlainly } from "../refusal";
import type { Run, Word } from "./Card";
import Modal from "./Modal";
import { Feedback } from "./RowNotes";
import { mild, strong } from "./Rows";
import { held as isHeld, type Working } from "./working";

interface Props {
  busy: Working;
  tell: (word?: Word) => void;
  fail: (word?: Word) => void;
  quietly: Run;
}

/** One text, written once: what is shown is what is copied and what is saved. */
export default function Reporting({ busy, tell, fail, quietly }: Props) {
  const held = isHeld(busy, "report");
  const [paper, setPaper] = useState<ReportText | null>(null);

  const written = (): Promise<ReportText> =>
    paper !== null
      ? Promise.resolve(paper)
      : report().then((made) => {
          setPaper(made);
          return made;
        });

  const showReport = () => {
    if (held || paper !== null) return;
    quietly("report", report(), setPaper);
  };

  const saveReport = () => {
    if (held) return;
    written()
      .then((made) =>
        save({ defaultPath: made.name, filters: [{ name: "Tisty", extensions: ["txt"] }] }).then(
          (at) => {
            if (typeof at !== "string") return;
            quietly(
              "report",
              () => keepReport(at, made.text),
              () => tell({ card: "report", text: fill("reportKept", at) }),
            );
          },
        ),
      )
      .catch((e) => fail({ card: "report", text: saidPlainly(e) }));
  };

  const copyReport = () => {
    if (held) return;
    written()
      .then((made) => copied(made.text))
      .then(() => tell({ card: "report", text: t("reportCopied") }))
      .catch(() => fail({ card: "report", text: t("reportNoClipboard") }));
  };

  return (
    <>
      <p className="text-[12.5px] leading-relaxed text-soft">
        {t("reportWhat")} <span className="text-ink">{t("reportNeverSent")}</span>{" "}
        {t("reportYours")}
      </p>

      <p className="mt-2.5 text-[11.5px] leading-relaxed text-faint">{t("reportNever")}</p>

      <details className="mt-2.5" onToggle={showReport}>
        <summary className="cursor-pointer text-[12.5px] text-accent">{t("reportShow")}</summary>
        <pre className="scroller mt-2 max-h-[22rem] overflow-x-auto rounded-[10px] bg-hover px-3 py-2.5 font-mono text-[11.5px] leading-relaxed text-soft">
          {paper?.text ?? "…"}
        </pre>
      </details>

      <div className="mt-2.5 flex flex-wrap items-center gap-2.5">
        <button type="button" disabled={held} onClick={saveReport} className={strong}>
          {t("reportSave")}
        </button>
        <button type="button" disabled={held} onClick={copyReport} className={mild}>
          {t("reportCopy")}
        </button>
      </div>
      <Feedback which="report" />
    </>
  );
}

export function ReportOpen({ onClose, ...cards }: Props & { onClose: () => void }) {
  return (
    <Modal title={t("reportTitle")} wide onClose={onClose}>
      <Reporting {...cards} />
      <div className="mt-5 flex justify-end">
        <button type="button" onClick={onClose} className={mild}>
          {t("close")}
        </button>
      </div>
    </Modal>
  );
}
