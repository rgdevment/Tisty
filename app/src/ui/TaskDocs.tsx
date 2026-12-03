import { useAsked } from "../asked";
import type { Filed } from "../core";
import { t } from "../locales";
import { docsWithTask } from "../mothers";
import { PaperRow } from "./CitedBy";
import Section from "./Section";

interface Props {
  task: string;
  papers?: readonly Filed[];
  onDoc?: (id: string) => void;
  onError?: (problem: unknown) => void;
}

export default function TaskDocs({ task, papers, onDoc, onError }: Props) {
  const named = (papers ?? []).map((one) => `${one.file}:${one.withTask?.id ?? ""}`).join("|");
  const files = useAsked(() => docsWithTask(task), [task, named], onError) ?? [];
  const docs = files.flatMap((file) => papers?.find((one) => one.file === file) ?? []);
  if (docs.length === 0) return null;

  return (
    <>
      <Section label={t("taskDocument")} />
      <div>
        {docs.map((doc) => (
          <PaperRow
            key={doc.id}
            glyph={doc.away ? "▢" : "▤"}
            title={doc.title}
            under={doc.goneWithTask ? t("taskDocumentAway") : null}
            away={doc.away}
            onOpen={() => onDoc?.(doc.file)}
          />
        ))}
      </div>
    </>
  );
}
