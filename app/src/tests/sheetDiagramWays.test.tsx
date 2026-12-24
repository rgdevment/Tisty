import { cleanup, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";

const side = vi.hoisted(() => ({ own: true }));
const given = vi.hoisted(() => [] as { onDiagram?: unknown; onDiagramExport?: unknown }[]);

vi.mock("../plugins/handed", async (whole) => ({
  ...(await whole<typeof import("../plugins/handed")>()),
  useTistyDrawsMermaid: () => side.own,
}));
vi.mock("../ui/Page", () => ({
  default: (props: (typeof given)[number]) => {
    given.push(props);
    return null;
  },
}));

import Sheet from "../ui/Sheet";

afterEach(() => {
  cleanup();
  given.length = 0;
  side.own = true;
});

it.each([
  ["Tisty opens its window and exports it", true],
  ["a plugin brings both, so Tisty offers neither", false],
])("on the sheet of a document with a diagram, %s", (_, own) => {
  side.own = own;
  render(
    <Sheet
      onAside={() => {}}
      file="a.md"
      value={"# A\n\n```mermaid\ngantt\n```\n"}
      label="A"
      onWrite={() => {}}
      wholeable
    />,
  );

  const last = given[given.length - 1];
  expect(Boolean(last.onDiagram)).toBe(own);
  expect(Boolean(last.onDiagramExport)).toBe(own);
});
