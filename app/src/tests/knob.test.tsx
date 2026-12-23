import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Knob } from "../ui/Rows";

const drawn = (on: boolean) => {
  render(<Knob on={on} label="Sync" onPress={() => {}} />);
  const track = screen.getByRole("switch", { name: "Sync" });
  return { track, thumb: track.firstElementChild as HTMLElement };
};

describe("a switch shows where it stands", () => {
  it("is outlined and holds a grey thumb while off", () => {
    const { track, thumb } = drawn(false);

    expect(track.getAttribute("aria-checked")).toBe("false");
    expect([...track.classList]).toEqual(
      expect.arrayContaining(["border-faint", "bg-transparent"]),
    );
    expect([...thumb.classList]).toEqual(expect.arrayContaining(["bg-faint", "left-px"]));
  });

  it("fills with the accent while on", () => {
    const { track, thumb } = drawn(true);

    expect(track.getAttribute("aria-checked")).toBe("true");
    expect([...track.classList]).toEqual(expect.arrayContaining(["border-accent", "bg-accent"]));
    expect([...thumb.classList]).toEqual(expect.arrayContaining(["bg-bg", "left-[15px]"]));
  });
});
