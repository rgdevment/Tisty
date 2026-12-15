import { act, fireEvent, render, screen } from "@testing-library/react";
import { useRef } from "react";
import { describe, expect, it, vi } from "vitest";
import { t } from "../locales";
import PastedNotice from "../ui/PastedNotice";
import { PASTED_SHAPED, type PastedShaped } from "../ui/pagePasting";

function Room() {
  const room = useRef<HTMLDivElement>(null);
  return (
    <div ref={room}>
      <article className="page" data-testid="page" />
      <PastedNotice room={room} />
    </div>
  );
}

const told = (offer: PastedShaped) =>
  act(() => {
    screen
      .getByTestId("page")
      .dispatchEvent(new CustomEvent(PASTED_SHAPED, { bubbles: true, detail: offer }));
  });

describe("the notice of a paste that became headings or lists", () => {
  it("pastes the letters as text when asked, and goes", () => {
    render(<Room />);
    const asText = vi.fn(() => true);
    told({ asText, gone: () => false });
    expect(screen.getByText(t("pastedShaped"))).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: t("pastedAsText") }));
    expect(asText).toHaveBeenCalledOnce();
    expect(screen.queryByText(t("pastedShaped"))).toBeNull();
  });

  it("goes once anything else is written", () => {
    render(<Room />);
    let written = false;
    told({ asText: () => false, gone: () => written });
    written = true;
    act(() => {
      vi.advanceTimersByTime(500);
    });
    expect(screen.queryByText(t("pastedShaped"))).toBeNull();
  });

  it("goes by itself after a while", () => {
    render(<Room />);
    told({ asText: () => false, gone: () => false });
    act(() => {
      vi.advanceTimersByTime(10_500);
    });
    expect(screen.queryByText(t("pastedShaped"))).toBeNull();
  });
});
