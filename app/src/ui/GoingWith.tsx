import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { askWith, type Leaving } from "../closing";
import { fill, t } from "../locales";
import Modal from "./Modal";

interface Asking {
  leaving: Leaving[];
  done: (staying: string[] | null) => void;
}

const QUIET = "rounded-md px-2.5 py-1 text-[12.5px] text-faint hover:bg-hover";
const FIRM = "rounded-md border border-line px-3 py-1 text-[12.5px] hover:border-ink";

/// Asks, as a task closes, whether the documents that name it leave the library with it.
export default function GoingWith() {
  const [asking, setAsking] = useState<Asking | null>(null);
  useEffect(() => {
    askWith((leaving) => new Promise((done) => setAsking({ leaving, done })));
    return () => askWith(null);
  }, []);
  if (!asking) return null;
  const answer = (staying: string[] | null) => {
    asking.done(staying);
    setAsking(null);
  };
  return <Question leaving={asking.leaving} onAnswer={answer} />;
}

function Question({
  leaving,
  onAnswer,
}: {
  leaving: Leaving[];
  onAnswer: (staying: string[] | null) => void;
}) {
  const first = useRef<HTMLButtonElement>(null);
  const [going, setGoing] = useState(() => new Set(leaving.map((one) => one.file)));
  const one = leaving.length === 1 ? leaving[0] : null;
  const files = leaving.map((doc) => doc.file);
  return createPortal(
    // Escape calls the closing off: nothing closes and nothing is said.
    <Modal title={t("closingDocTitle")} first={first} onClose={() => onAnswer(null)}>
      {one ? (
        <>
          <p className="px-1 text-[13px] leading-relaxed text-soft">
            {fill("closingOne", one.title)}
          </p>
          <div className="mt-4 flex justify-end gap-2">
            <button type="button" onClick={() => onAnswer([one.file])} className={QUIET}>
              {t("closingNo")}
            </button>
            <button ref={first} type="button" onClick={() => onAnswer([])} className={FIRM}>
              {t("closingYes")}
            </button>
          </div>
        </>
      ) : (
        <>
          <p className="px-1 text-[13px] leading-relaxed text-soft">{t("closingMany")}</p>
          <ul className="mt-3 flex flex-col gap-1 px-1">
            {leaving.map((doc) => (
              <li key={doc.file}>
                <label className="flex items-center gap-2 text-[13px]">
                  <input
                    type="checkbox"
                    checked={going.has(doc.file)}
                    onChange={(e) => {
                      const next = new Set(going);
                      if (e.target.checked) next.add(doc.file);
                      else next.delete(doc.file);
                      setGoing(next);
                    }}
                  />
                  {doc.title}
                </label>
              </li>
            ))}
          </ul>
          <div className="mt-4 flex justify-end gap-2">
            <button type="button" onClick={() => onAnswer(null)} className={QUIET}>
              {t("cancel")}
            </button>
            <button
              ref={first}
              type="button"
              onClick={() => onAnswer(files.filter((file) => !going.has(file)))}
              className={FIRM}
            >
              {t("closingClose")}
            </button>
          </div>
        </>
      )}
    </Modal>,
    document.body,
  );
}
