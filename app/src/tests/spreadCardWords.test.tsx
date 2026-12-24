import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { Task } from "../core";
import SpreadCard, { type Look } from "../ui/SpreadCard";

const TITLE = "Preparar «electrodomésticos», y  la luz";

const card = (look: Look, title = TITLE) => {
  const task = { id: "t1", title, status: "open", tags: [], steps: [] } as unknown as Task;
  render(
    <SpreadCard task={task} hand={{ held: null, over: null, grip: () => ({}) }} look={look} />,
  );
  return screen.getByRole("button");
};

const boxes = (one: HTMLElement) =>
  [...one.querySelectorAll(".inline-block")].map((box) => box.textContent?.replace(/\u00ad/g, ""));

describe("the words of a card in the week", () => {
  it("boxes each long word with its punctuation, so it moves whole before it splits", () => {
    const one = card("card");
    expect(boxes(one)).toEqual(["Preparar", "«electrodomésticos»,"]);
    expect(one.textContent?.replace(/\u00ad/g, "")).toBe(TITLE);
  });

  it("boxes no text without spaces, which would escape the clamp whole", () => {
    expect(boxes(card("card", "今週の会議の資料を準備してから全員に送る"))).toEqual([]);
  });

  it("keeps the soft breaks out of the name and the tooltip", () => {
    const one = card("card");
    expect(one.getAttribute("aria-label")).toContain(TITLE);
    expect(one.title).toBe(TITLE);
  });

  it("leaves the looks of one line as they are written", () => {
    const one = card("line");
    expect(boxes(one)).toEqual([]);
    expect(one.textContent).toBe(TITLE);
  });
});
