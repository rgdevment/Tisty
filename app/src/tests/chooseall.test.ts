import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { allChosen } from "../ui/wholeKeys";
import { inTheRepo } from "./repo";

const SCRIPT = readFileSync(
  inTheRepo("app/src-tauri/src/platform/macos/choose_all.js"),
  "utf8",
).trim();

const asked = (): unknown => new Function(`return ${SCRIPT}`)();

const own = window as Window & { tistyAllChosen?: () => void };
const exec = vi.fn(() => true);

const framed = (page: Document = document) => {
  const frame = page.createElement("iframe");
  page.body.append(frame);
  return frame;
};

const plugin = (page?: Document) => {
  const frame = framed(page);
  Object.defineProperty(frame, "contentDocument", { value: null });
  return frame;
};

const field = (page: Document = document) => {
  const input = page.createElement("input");
  input.value = "hola";
  page.body.append(input);
  return input;
};

describe("the script the Mac's Select All runs in the window", () => {
  beforeEach(() => {
    Object.defineProperty(document, "execCommand", { value: exec, configurable: true });
  });

  afterEach(() => {
    document.body.innerHTML = "";
    own.tistyAllChosen = undefined;
    delete (document as { execCommand?: unknown }).execCommand;
    exec.mockClear();
  });

  it.each([
    ["that takes its own steps", true],
    ["that has none", false],
  ])("leaves a focused plugin to WebKit in a window %s, and chooses nothing itself", (_, steps) => {
    const page = vi.fn();
    if (steps) own.tistyAllChosen = page;
    plugin().focus();
    expect(asked()).toBe(true);
    expect(page).not.toHaveBeenCalled();
    expect(exec).not.toHaveBeenCalled();
  });

  it("leaves to WebKit a plugin's block inside a sheet", () => {
    const page = vi.fn();
    own.tistyAllChosen = page;
    const sheet = framed();
    const block = plugin(sheet.contentDocument as Document);
    sheet.focus();
    block.focus();
    expect(asked()).toBe(true);
    expect(page).not.toHaveBeenCalled();
  });

  it("keeps a sheet's own steps while its words have the focus, with a plugin's block beside them", () => {
    const page = vi.fn();
    own.tistyAllChosen = page;
    const sheet = framed();
    plugin(sheet.contentDocument as Document);
    sheet.focus();
    expect(asked()).toBe(false);
    expect(page).toHaveBeenCalledOnce();
  });

  it("chooses the words of a field inside a sheet by the window's own steps", () => {
    own.tistyAllChosen = () => allChosen(document);
    const sheet = framed();
    const input = field(sheet.contentDocument as Document);
    sheet.focus();
    input.focus();
    expect(asked()).toBe(false);
    expect([input.selectionStart, input.selectionEnd]).toEqual([0, 4]);
  });

  it("chooses as the system does in a window without steps of its own", () => {
    const input = field();
    input.focus();
    expect(asked()).toBe(false);
    expect([input.selectionStart, input.selectionEnd]).toEqual([0, 4]);
    expect(exec).not.toHaveBeenCalled();
    input.blur();
    expect(asked()).toBe(false);
    expect(exec).toHaveBeenCalledWith("selectAll");
  });
});
