import { afterEach, describe, expect, it } from "vitest";
import { type PageWriting, writtenOn } from "../ui/pageWriting";

const WIDGET = "```widget\n<b>42</b>\n```";

// The sheet as the core draws it for `lead` written over the widget, with the places those words have.
const sheetOf = (lead: string, below = "Abajo") => {
  const at = lead ? lead.length + 2 : 0;
  const end = at + WIDGET.length;
  const line = lead
    ? `<p data-at="0-${lead.length}"><span data-src="0-${lead.length}">${lead}</span></p>`
    : "";
  const words = `${end + 2}-${end + 2 + below.length}`;
  return (
    `${line}<figure class="widget" data-at="${at}-${end}" contenteditable="false"><iframe></iframe></figure>` +
    `<p data-at="${words}"><span data-src="${words}">${below}</span></p>`
  );
};

let writing: PageWriting | null = null;

afterEach(() => {
  writing?.stop();
  writing = null;
  document.body.innerHTML = "";
});

const opened = (lead: string) => {
  let text = `${lead ? `${lead}\n\n` : ""}${WIDGET}\n\nAbajo\n`;
  const redrawn: string[] = [];
  document.body.innerHTML = `<article class="page">${sheetOf(lead)}</article>`;
  writing = writtenOn(document, {
    aside: () => () => {},
    text: () => text,
    write: (next) => {
      text = next;
    },
    shown: () => {},
    redraw: (now) => redrawn.push(now),
    near: () => Promise.reject(new Error("no core here")),
    dressed: () => {},
    translator: { fromHtml: async () => "", fromText: async () => null },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
  });
  const words = document.querySelector("[data-src]")?.firstChild as Text;
  document.getSelection()?.collapse(words, words.length);
  return { text: () => text, redrawn };
};

const sheet = () => document.querySelector(".page") as HTMLElement;

const typed = (said: string) => {
  for (const data of said)
    sheet().dispatchEvent(
      new InputEvent("beforeinput", {
        inputType: "insertText",
        data,
        bubbles: true,
        cancelable: true,
      }),
    );
};

const landed = (lead: string, below?: string) => {
  sheet().innerHTML = sheetOf(lead, below);
  writing?.drawn();
};

describe("a whole sheet that lands behind the letters typed over a widget", () => {
  it("leaves the next letters after the last one, never in the widget's fence", async () => {
    const page = opened("S");
    typed("i");
    await expect.poll(() => page.redrawn.length).toBe(1);
    typed("gu");
    landed("Si");
    expect(writing?.caretAt()).toBe(4);
    typed("e");
    expect(page.text()).toBe(`Sigue\n\n${WIDGET}\n\nAbajo\n`);
  });

  it("shows the caret where the older words end until the newer ones are drawn", async () => {
    const page = opened("S");
    typed("i");
    await expect.poll(() => page.redrawn.length).toBe(1);
    typed("gu");
    landed("Si");
    const held = document.getSelection();
    expect(held?.anchorNode?.textContent).toBe("Si");
    expect(held?.anchorOffset).toBe(2);
    await expect
      .poll(() => page.redrawn)
      .toEqual(["Si", "Sigu"].map((one) => `${one}\n\n${WIDGET}\n\nAbajo\n`));
    landed("Sigu");
    expect(document.getSelection()?.anchorNode?.textContent).toBe("Sigu");
    expect(document.getSelection()?.anchorOffset).toBe(4);
  });

  it("keeps a line begun over a widget in one piece when the sheet that lands has no such line yet", async () => {
    const page = opened("");
    typed("s");
    await expect.poll(() => page.redrawn.length).toBe(1);
    writing?.begin(0, "", sheet());
    typed("Si");
    landed("", "Abajos");
    const line = document.querySelector("[data-ghost]");
    expect(line).not.toBeNull();
    expect(sheet().firstElementChild).toBe(line);
    expect(document.getSelection()?.anchorNode).toBe(line);
    typed("gue");
    expect(page.text()).toBe(`Sigue\n\n${WIDGET}\n\nAbajos\n`);
  });
});
