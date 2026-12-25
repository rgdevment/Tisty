import { save as intoFile } from "@tauri-apps/plugin-dialog";
import { type RefObject, useEffect, useRef, useState } from "react";
import type { Design } from "tisty-editor/read";
import { writtenAcrossOf } from "tisty-editor/read";
import { docDrawn, docRead, type Filed, keepFile, type Paper } from "../core";
import { t } from "../locales";
import { inTextOrder } from "../paging";
import { type LentPages, lentIn } from "../plugins/lending";
import { saidPlainly } from "../refusal";
import Modal from "./Modal";
import PdfTicks from "./PdfTicks";
import { usePreviewing } from "./previewing";
import { pdfOf, STAMPING, type Stamp, type Stamping, seenNow, stampOf } from "./printing";
import { leftAsCode } from "./useLeaving";
import { clearOfChrome } from "./WindowChrome";
import type { Dateline } from "./webPage";

/** What leaves of a document and its pages, and whom the blocks of each go to. */
export interface Book {
  readonly bodies: string[];
  readonly lent?: LentPages;
  readonly file?: string;
}

interface Asked {
  open: Filed | null;
  known: Filed[];
  told: string[];
  body: string;
  drawn: RefObject<Window | null>;
  leaf: Paper;
  landscape: boolean;
  design: Design;
  dateline?: Dateline;
  called: string;
  onError: (problem: unknown) => void;
}

export const usePdfOut = (asked: Asked) => {
  const { open, known, told, body, drawn, leaf, landscape, design, dateline, called, onError } =
    asked;
  const [making, setMaking] = useState(false);
  const [seeing, setSeeing] = useState<string | null>(null);
  const [pdfAsked, setPdfAsked] = useState(false);
  const [stamping, setStamping] = useState<Stamping>(STAMPING);

  // What leaves is the book as it reads, not as the log last settled it.
  const book = async () => {
    if (!open) return null;
    const pages = inTextOrder(
      known.filter((one) => one.pageOf === open.id),
      told,
    );
    return { pages, written: await Promise.all(pages.map((one) => docRead(one.file))) };
  };

  const lentTo = async (first: string, pages: readonly Filed[]) => {
    const files = [first, ...pages.map((one) => one.file)];
    const to = await lentIn(files);
    return files.map(to);
  };

  const bodies = () => book().then((read) => read && [body, ...read.written]);

  const leaves = async (): Promise<Book | null> => {
    const read = await book();
    if (!open || !read) return null;
    const lent = await lentTo(open.file, read.pages);
    return { bodies: [body, ...read.written], lent, file: open.file };
  };

  const blobOf = async (stamp: Stamp): Promise<Awaited<ReturnType<typeof pdfOf>> | null> => {
    const read = await leaves();
    if (!read) return null;
    await drawn.current?.document.fonts?.ready;
    const seen = await seenNow(
      drawn.current?.document,
      body,
      docDrawn,
      writtenAcrossOf(leaf, landscape),
    );
    const sheet = { leaf, landscape, stamp, design, ...seen, dateline };
    return pdfOf(read.bodies, sheet, read.lent, read.file);
  };

  const see = async (chosen: Stamping) => {
    if (!open || making) return;
    setMaking(true);
    try {
      const made = await blobOf(await stampOf(open.file, body, chosen));
      if (!made) return;
      setSeeing(URL.createObjectURL(made.blob));
      if (made.notDrawn) onError(leftAsCode(made.notDrawn));
    } catch (e) {
      onError(saidPlainly(e));
    } finally {
      setMaking(false);
    }
  };

  // What the preview shows is what the export dialog then offers, so the two never disagree.
  const restamp = (chosen: Stamping) => {
    setStamping(chosen);
    void see(chosen);
  };

  const preview = () => see(stamping);

  const asking = useRef({ preview: () => {}, toPdf: () => {} });

  useEffect(() => {
    const see = () => asking.current.preview();
    const keep = () => asking.current.toPdf();
    window.addEventListener("tisty:see-pdf", see);
    window.addEventListener("tisty:to-pdf", keep);
    return () => {
      window.removeEventListener("tisty:see-pdf", see);
      window.removeEventListener("tisty:to-pdf", keep);
    };
  }, []);

  const shut = () => {
    if (seeing) URL.revokeObjectURL(seeing);
    setSeeing(null);
  };

  const toPdf = () => {
    if (!open || making) return;
    setPdfAsked(true);
  };

  const madePdf = async (chosen: Stamping) => {
    if (!open || making) return;
    setPdfAsked(false);
    setMaking(true);
    try {
      const made = await blobOf(await stampOf(open.file, body, chosen));
      if (!made) return;
      const where = await intoFile({
        defaultPath: `${called || t("untitledDoc")}.pdf`,
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (!where) return;
      const bytes = new Uint8Array(await made.blob.arrayBuffer());
      await keepFile(where, Array.from(bytes));
      if (made.notDrawn) onError(leftAsCode(made.notDrawn));
    } catch (e) {
      onError(saidPlainly(e));
    } finally {
      setMaking(false);
    }
  };

  asking.current = { preview, toPdf };

  usePreviewing(Boolean(seeing));

  const showing = seeing;
  useEffect(() => {
    return () => {
      if (showing) URL.revokeObjectURL(showing);
    };
  }, [showing]);

  const nowAt = open?.file;
  const wasAt = useRef(nowAt);
  useEffect(() => {
    if (wasAt.current === nowAt) return;
    wasAt.current = nowAt;
    setSeeing((was) => {
      if (was) URL.revokeObjectURL(was);
      return null;
    });
  }, [nowAt]);

  return {
    bodies,
    leaves,
    making,
    view: (
      <>
        {seeing && (
          <div className="absolute inset-0 z-40 flex flex-col bg-veil">
            <div className={`flex h-9 shrink-0 items-center gap-2 pl-3 ${clearOfChrome}`}>
              <button
                type="button"
                onClick={shut}
                className="rounded-md bg-bg px-2.5 py-1 text-[11.5px] text-soft hover:text-ink"
              >
                {t("previewBack")}
              </button>
              <div className="flex-1" />
              <PdfTicks barred stamping={stamping} disabled={making} onStamp={restamp} />
            </div>
            <iframe src={seeing} title={t("seePdf")} className="min-h-0 flex-1 border-0 bg-bg" />
          </div>
        )}
        {pdfAsked && open && (
          <Modal title={t("toPdf")} onClose={() => setPdfAsked(false)}>
            <p className="mt-3 text-[12.5px] leading-relaxed text-soft">{t("pdfSignWhy")}</p>
            <PdfTicks stamping={stamping} onStamp={setStamping} />
            <div className="mt-5 flex items-center justify-end gap-2 text-[12.5px]">
              <button
                type="button"
                onClick={() => setPdfAsked(false)}
                className="rounded-[10px] px-3 py-1.5 text-faint hover:text-ink"
              >
                {t("cancel")}
              </button>
              <button
                type="button"
                onClick={() => madePdf(stamping)}
                className="cursor-pointer rounded-[10px] bg-accent px-3.5 py-1.5 text-bg"
              >
                {t("toPdfDo")}
              </button>
            </div>
          </Modal>
        )}
      </>
    ),
  };
};
