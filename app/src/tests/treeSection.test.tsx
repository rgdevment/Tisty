import { fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt } from "../locales";
import TreeSection, { type Sections, sectionKey } from "../ui/TreeSection";

const keyed = vi.fn();

const rowOf = (key: string) => ({ "data-row": key, onKeyDown: keyed }) as never;

function Held({ add, start = [] }: Readonly<{ add?: React.ReactNode; start?: string[] }>) {
  const [shut, setShut] = useState<Set<string>>(new Set(start));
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
    <ul>
      <TreeSection
        id="section:a:skills"
        label="agentGroupSkills"
        depth={1}
        step={12}
        add={add}
        rowOf={rowOf}
        sections={sections}
      >
        <li>one</li>
        <li>two</li>
      </TreeSection>
    </ul>
  );
}

const heading = () => screen.getByRole("button", { name: /^(Close|Open) Skills$/ });

beforeEach(() => {
  adopt("en");
  keyed.mockClear();
});

describe("sectionKey", () => {
  it("names a section by its scope and its name", () => {
    expect(sectionKey("G", "rules")).toBe("section:G:rules");
  });
});

describe("TreeSection", () => {
  it("arrives open, with its rows inside the list it controls", () => {
    render(<Held />);
    const button = heading();
    expect(button.getAttribute("aria-expanded")).toBe("true");
    expect(button.getAttribute("aria-label")).toBe("Close Skills");
    expect(button.getAttribute("aria-controls")).toBe("holds-section:a:skills");
    expect(button.getAttribute("data-row")).toBe("section:a:skills");
    const list = document.getElementById("holds-section:a:skills");
    expect(list?.tagName).toBe("UL");
    expect(list?.textContent).toBe("onetwo");
  });

  it("indents the heading by its depth", () => {
    render(<Held />);
    expect(heading().style.paddingLeft).toBe(`${8 + 12 + 4}px`);
  });

  it("hides and shows its rows with a click", () => {
    render(<Held />);
    fireEvent.click(heading());
    expect(screen.queryByText("one")).toBeNull();
    expect(document.getElementById("holds-section:a:skills")).toBeNull();
    expect(heading().getAttribute("aria-expanded")).toBe("false");
    expect(heading().getAttribute("aria-label")).toBe("Open Skills");
    fireEvent.click(heading());
    expect(screen.getByText("one")).toBeTruthy();
    expect(heading().getAttribute("aria-expanded")).toBe("true");
  });

  it("closes with ArrowLeft and opens with ArrowRight, and ignores them the other way round", () => {
    render(<Held />);
    fireEvent.keyDown(heading(), { key: "ArrowRight" });
    expect(screen.getByText("one")).toBeTruthy();
    fireEvent.keyDown(heading(), { key: "ArrowLeft" });
    expect(screen.queryByText("one")).toBeNull();
    fireEvent.keyDown(heading(), { key: "ArrowLeft" });
    expect(screen.queryByText("one")).toBeNull();
    fireEvent.keyDown(heading(), { key: "ArrowRight" });
    expect(screen.getByText("one")).toBeTruthy();
    expect(keyed).toHaveBeenCalledTimes(2);
  });

  it("hands every other key to the row of the tree", () => {
    render(<Held />);
    fireEvent.keyDown(heading(), { key: "ArrowDown" });
    fireEvent.keyDown(heading(), { key: "Home" });
    expect(keyed).toHaveBeenCalledTimes(2);
    expect(keyed.mock.calls[0][0].key).toBe("ArrowDown");
    expect(screen.getByText("one")).toBeTruthy();
  });

  it("starts shut when its key is shut", () => {
    render(<Held start={["section:a:skills"]} />);
    expect(heading().getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByText("one")).toBeNull();
  });

  it("draws the plus beside the heading, and a click on it opens a shut section", () => {
    const onAdd = vi.fn();
    render(
      <Held
        start={["section:a:skills"]}
        add={
          <button type="button" onClick={onAdd}>
            plus
          </button>
        }
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "plus" }));
    expect(onAdd).toHaveBeenCalledOnce();
    expect(heading().getAttribute("aria-expanded")).toBe("true");
    expect(screen.getByText("one")).toBeTruthy();
  });

  it("leaves an open section open when its plus is clicked", () => {
    render(
      <Held
        add={
          <button type="button" onClick={() => {}}>
            plus
          </button>
        }
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "plus" }));
    expect(heading().getAttribute("aria-expanded")).toBe("true");
  });
});
