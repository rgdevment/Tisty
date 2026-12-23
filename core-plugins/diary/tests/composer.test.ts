import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { composer, NOTE_AT_MOST, type Written } from "../src/composer";
import { wordsIn } from "../src/words";

const words = wordsIn("en");
let keep: ReturnType<typeof vi.fn<(written: Written) => Promise<unknown>>>;
let made: ReturnType<typeof composer>;

const text = () => made.box.querySelector("textarea") as HTMLTextAreaElement;
const stick = () => made.box.querySelector(".stick") as HTMLButtonElement;
const send = () => made.box.querySelector(".send") as HTMLButtonElement;
const trouble = () => made.box.querySelector("p") as HTMLParagraphElement;
const write = (said: string) => {
  text().value = said;
  text().dispatchEvent(new Event("input"));
};
const press = (key: string, more: KeyboardEventInit = {}) => {
  const event = new KeyboardEvent("keydown", { key, cancelable: true, ...more });
  text().dispatchEvent(event);
  return event;
};

beforeEach(() => {
  keep = vi.fn(async (_: Written): Promise<unknown> => undefined);
  made = composer(words, keep);
  document.body.append(made.box);
});

afterEach(() => {
  vi.restoreAllMocks();
  document.body.replaceChildren();
});

describe("the box to write today", () => {
  it("keeps what was written, trimmed, and empties itself", async () => {
    expect(send().disabled).toBe(true);
    write("  It rained  ");
    expect(send().disabled).toBe(false);
    send().click();

    await vi.waitFor(() => expect(text().value).toBe(""));
    expect(keep).toHaveBeenCalledExactlyOnceWith({ text: "It rained", note: false });
    expect(send().disabled).toBe(true);
  });

  it("asks nothing of a form, which the frame of a plugin never sends", () => {
    expect(document.querySelector("form, [type=submit]")).toBeNull();
  });

  it("keeps nothing when only blanks were written", () => {
    write("   ");
    send().click();
    expect(keep).not.toHaveBeenCalled();
  });

  it("keeps with Ctrl+Enter, and leaves a plain Enter to the text", async () => {
    write("One");
    expect(press("Enter").defaultPrevented).toBe(false);
    expect(keep).not.toHaveBeenCalled();
    expect(press("Enter", { ctrlKey: true }).defaultPrevented).toBe(true);
    await vi.waitFor(() => expect(keep).toHaveBeenCalledOnce());
  });

  it("keeps with the command key on a Mac", async () => {
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue("Macintosh");
    write("One");
    press("Enter", { ctrlKey: true });
    expect(keep).not.toHaveBeenCalled();
    press("Enter", { metaKey: true });
    await vi.waitFor(() => expect(keep).toHaveBeenCalledOnce());
  });

  it("sticks a note with Enter alone, on one line, and goes back to writing", async () => {
    write("one\n two");
    stick().click();
    expect(stick().getAttribute("aria-pressed")).toBe("true");
    expect(text().value).toBe("one two");
    expect(text().placeholder).toContain("140");

    press("Enter");
    await vi.waitFor(() => expect(stick().getAttribute("aria-pressed")).toBe("false"));
    expect(keep).toHaveBeenCalledWith({ text: "one two", note: true });
  });

  it("cuts no note that is too long: it says so and leaves every word", async () => {
    const long = "x".repeat(NOTE_AT_MOST + 60);
    keep.mockRejectedValueOnce(new Error("invalid"));
    stick().click();
    expect(text().hasAttribute("maxlength")).toBe(false);
    write(long);
    press("Enter");

    await vi.waitFor(() => expect(trouble().hidden).toBe(false));
    expect(trouble().textContent).toBe(words.reasons.invalid);
    expect(keep).toHaveBeenCalledWith({ text: long, note: true });
    expect(text().value).toBe(long);
    expect(stick().getAttribute("aria-pressed")).toBe("true");
  });

  it("leaves the note with Escape and keeps the words", () => {
    stick().click();
    write("half a note");
    press("Escape");
    expect(stick().getAttribute("aria-pressed")).toBe("false");
    expect(text().value).toBe("half a note");
  });

  it("gives back every word and line when a note was not meant", () => {
    const long = `one\n two ${"x".repeat(200)}`;
    write(long);
    stick().click();
    expect(text().value).toBe(long.replace("\n ", " "));
    stick().click();
    expect(text().value).toBe(long);
  });

  it("does not keep while a word is still being composed", () => {
    stick().click();
    write("か");
    press("Enter", { isComposing: true });
    expect(keep).not.toHaveBeenCalled();
  });

  it("keeps once however many times it is asked meanwhile", async () => {
    let end: () => void = () => undefined;
    keep.mockReturnValue(
      new Promise<void>((done) => {
        end = done;
      }),
    );
    write("One");
    send().click();
    send().click();
    expect(send().disabled).toBe(true);
    end();
    await vi.waitFor(() => expect(text().value).toBe(""));
    expect(keep).toHaveBeenCalledOnce();
  });

  it("leaves in the box what was typed while the entry before was being kept", async () => {
    let end: () => void = () => undefined;
    keep.mockReturnValue(
      new Promise<void>((done) => {
        end = done;
      }),
    );
    write("One");
    send().click();
    write("One\nTwo");
    end();
    await vi.waitFor(() => expect(text().value).toBe("Two"));
    expect(send().disabled).toBe(false);
  });

  it("throws away no change made to the words while they were being kept", async () => {
    let end: () => void = () => undefined;
    keep.mockReturnValue(
      new Promise<void>((done) => {
        end = done;
      }),
    );
    write("It rained");
    send().click();
    write("Today: It rained");
    end();
    await vi.waitFor(() => expect(send().disabled).toBe(false));
    expect(text().value).toBe("Today: It rained");
  });

  it("says why it could not be kept and leaves the words where they were", async () => {
    keep.mockRejectedValueOnce(new Error("locked"));
    write("One");
    send().click();
    await vi.waitFor(() => expect(trouble().hidden).toBe(false));
    expect(trouble().textContent).toBe(words.reasons.locked);
    expect(trouble().getAttribute("role")).toBe("alert");
    expect(text().value).toBe("One");

    send().click();
    await vi.waitFor(() => expect(text().value).toBe(""));
    expect(trouble().hidden).toBe(true);
  });

  it("names its buttons in the language it is told", () => {
    made.say(wordsIn("es"));
    expect(text().placeholder).toBe("¿Qué pasó hoy?");
    expect(stick().getAttribute("aria-label")).toBe("Pegar nota");
    expect(send().title).toBe("Guardar");
  });
});
