import mermaid from "mermaid";
import { beforeAll, describe, expect, it } from "vitest";
import { readClasses } from "../../../../core-plugins/diagrams/src/ui/studio/classes";
import { readFlow } from "../../../../core-plugins/diagrams/src/ui/studio/flow";
import { kindOf } from "../../../../core-plugins/diagrams/src/ui/studio/framing";
import { readMind } from "../../../../core-plugins/diagrams/src/ui/studio/mindmap";
import { readSchema } from "../../../../core-plugins/diagrams/src/ui/studio/schema";
import {
  STARTS,
  type Start,
  startOf,
} from "../../../../core-plugins/diagrams/src/ui/studio/starting";

const valid = async (source: string) =>
  Boolean(await mermaid.parse(source, { suppressErrors: true }));

const READERS: Partial<Record<Start, (source: string) => unknown>> = {
  mindmap: readMind,
  erDiagram: readSchema,
  flowchart: readFlow,
  classDiagram: readClasses,
};

beforeAll(() => {
  mermaid.initialize({ startOnLoad: false });
});

describe("the example a new diagram begins with", () => {
  it("is valid Mermaid of its kind in every language, and the window can edit it", async () => {
    for (const language of ["en", "es"]) {
      for (const kind of STARTS) {
        const source = startOf(kind, language);
        const said = `${language} ${kind}`;
        expect(source.endsWith("\n"), said).toBe(true);
        expect(await valid(source), said).toBe(true);
        const written = ["other", "bars", "pie", "gantt"].includes(kind);
        expect(kindOf(source), said).toBe(written ? "other" : kind);
        if (READERS[kind]) expect(READERS[kind]?.(source), said).not.toBeNull();
      }
    }
  });
});
