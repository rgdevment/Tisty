import { fireEvent, render, screen, within } from "@testing-library/react";
import { useState } from "react";
import { beforeEach, describe, expect, it } from "vitest";
import { adopt } from "../locales";
import TreeSection, { type Sections, sectionKey } from "../ui/TreeSection";

const STEP = 12;

function Two({ scope = "here", depth = 0 }: Readonly<{ scope?: string; depth?: number }>) {
  const [shut, setShut] = useState<Set<string>>(new Set());
  const sections: Sections = {
    shut: (key) => shut.has(key),
    turn: (key) =>
      setShut((were) => {
        const next = new Set(were);
        if (!next.delete(key)) next.add(key);
        return next;
      }),
  };
  return (
    <>
      <output data-testid="shut">{[...shut].sort().join(",")}</output>
      <ul>
        {["Skills", "Rules"].map((label) => (
          <TreeSection
            key={label}
            id={sectionKey(scope, label)}
            named={label}
            depth={depth}
            step={STEP}
            rowOf={(key) => ({ "data-row": key }) as never}
            sections={sections}
          >
            <li>{`inside-${label}`}</li>
          </TreeSection>
        ))}
      </ul>
    </>
  );
}

const section = (name: RegExp) => screen.getByRole("button", { name });

beforeEach(() => adopt("en"));

describe("a section of the tree", () => {
  it("arrives open, holding what is in it", () => {
    render(<Two />);
    const button = section(/^Close Skills$/);
    expect(button.getAttribute("data-row")).toBe("section:here:Skills");
    expect(button.getAttribute("aria-expanded")).toBe("true");
    const holds = document.getElementById("holds-section:here:Skills") as HTMLElement;
    expect(within(holds).getByText("inside-Skills")).toBeTruthy();
  });

  it("collapses on its own and leaves the others standing", () => {
    render(<Two />);
    fireEvent.click(section(/^Close Skills$/));
    expect(screen.queryByText("inside-Skills")).toBeNull();
    expect(screen.getByText("inside-Rules")).toBeTruthy();
    fireEvent.click(section(/^Open Skills$/));
    expect(screen.getByText("inside-Skills")).toBeTruthy();
  });

  it("is keyed by its scope, so another folder keeps its own state", () => {
    render(<Two scope="desk" />);
    fireEvent.click(section(/^Close Rules$/));
    expect(screen.getByTestId("shut").textContent).toBe("section:desk:Rules");
  });

  it("indents its heading by its depth", () => {
    render(<Two depth={1} />);
    expect(parseInt(section(/^Close Skills$/).style.paddingLeft, 10)).toBe(8 + STEP + 4);
  });
});
