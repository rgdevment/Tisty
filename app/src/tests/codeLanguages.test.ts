import hljs from "highlight.js/lib/core";
import { common } from "lowlight";
import { describe, expect, it } from "vitest";
import { LANGUAGES, languageAt, spokenIn } from "../ui/codeLanguages";
import coloured from "../ui/codeLanguages.json";

const BODY = 'Uno\n\n```rs title="a.rs"\nfn a() {}\n```\n\n~~~\nplano\n~~~\n';
const TITLED = BODY.indexOf("```");
const BARE = BODY.indexOf("~~~");

describe("the language a code block is written in", () => {
  it("is read from the line that opens it, or none", () => {
    expect(languageAt(BODY, TITLED)).toBe("rs");
    expect(languageAt(BODY, BARE)).toBe("");
    expect(languageAt(BODY, 0)).toBeNull();
  });

  it("changes on that line alone, the title kept", () => {
    expect(spokenIn(BODY, TITLED, "rust")).toBe(BODY.replace("```rs", "```rust"));
    expect(spokenIn(BODY, BARE, "python")).toBe(BODY.replace("~~~\nplano", "~~~python\nplano"));
    expect(spokenIn(BODY, 0, "rust")).toBeNull();
  });

  it("keeps a word before a title when the language is taken away, and none without one", () => {
    expect(spokenIn(BODY, TITLED, "")).toBe(BODY.replace("```rs", "```text"));
    const named = spokenIn(BODY, BARE, "go") ?? "";
    expect(spokenIn(named, BARE, "")).toBe(BODY);
  });

  it("keeps a Windows line end where the line had one", () => {
    const crlf = "```js\r\nx\r\n```\r\n";
    expect(spokenIn(crlf, 0, "ts")).toBe("```ts\r\nx\r\n```\r\n");
  });
});

describe("the languages of Tisty, which no plugin may take", () => {
  it("are every one the sheet colours, by its name and by any other word", () => {
    const words = coloured.flatMap(({ tag, also }) => [tag, ...also]);
    const known = Object.entries(common).flatMap(([name, grammar]) => [
      name,
      ...(grammar(hljs).aliases ?? []),
    ]);

    expect([...words].sort()).toEqual([...new Set(known)].sort());
  });

  it("carry a name in the menu only where a person would choose one", () => {
    expect(LANGUAGES).toContainEqual(["cpp", "C++"]);
    expect(LANGUAGES.map(([tag]) => tag)).not.toContain("plaintext");
    expect(LANGUAGES).toHaveLength(31);
  });
});
