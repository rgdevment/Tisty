import { describe, expect, it } from "vitest";
import { addressed, docLink, docOf, dressed, taskLink } from "../markdown";

describe("an address that names a document of the store", () => {
  it("is known by its scheme and its document path, in any case, with or without folders", () => {
    for (const target of [
      "tisty://doc?id=dev_a-0002",
      "tisty://doc/a/b?id=dev_a-0002",
      "TISTY://DOC/a?id=dev_a-0002",
      "tisty://doc/personal/proyectos/validacion-de-datos?id=4nnctnme-0039",
      `tisty://doc?id=${"a".repeat(48)}-123456789012`,
    ])
      expect(addressed(target), target).toBe(true);
  });

  it("takes only the id the core takes: a lower-case key, a device of its letters and a short number", () => {
    for (const target of [
      "tisty://doc/x?ID=dev_a-0002",
      "tisty://doc/x?Id=dev_a-0002",
      "tisty://doc/x?id=DEV_A-0002",
      "tisty://doc/x?id=dev_a-1234567890123",
      `tisty://doc/x?id=${"a".repeat(49)}-1`,
      "tisty://doc/x?id=dev-a-0002",
    ])
      expect(addressed(target), target).toBe(false);
  });

  it("carries one well-formed id and nothing after it, as the core reads it", () => {
    for (const target of [
      "tisty://doc/personal/proyectos",
      "tisty://doc?id=x",
      "tisty://doc?id=",
      "tisty://doc?id=dev_a-0002%20",
      "tisty://doc?id=dev_a-0002&folder=x",
      "tisty://doc?folder=x&id=dev_a-0002",
      "tisty://doc/a?b?id=dev_a-0002",
      "tisty://doc/a#b?id=dev_a-0002",
      "tisty://doc/a?id=dev_a-0002#more",
    ])
      expect(addressed(target), target).toBe(false);
  });

  it("is not taken from an internal link, another kind of address or a look-alike", () => {
    for (const target of [
      "tisty:doc/x",
      "tisty://docs?id=x",
      "tisty://open?path=x",
      "tisty://task?id=x",
      "https://doc/a",
      "",
    ])
      expect(addressed(target), target).toBe(false);
  });
});

describe("a note the core drew, readied for the window", () => {
  it("drops the places in the source, which only the page needs", () => {
    const html = dressed('<p data-at="0-19"><strong>firm</strong> and <em>soft</em></p>');
    expect(html).toBe("<p><strong>firm</strong> and <em>soft</em></p>");
  });

  it("asks for what lives under the data root by name, and leaves the address empty", () => {
    const html = dressed(
      '<p data-at="0-32"><img src="attachments/ab/cd.png" alt="shot" loading="lazy"></p>',
    );
    expect(html).toContain('data-inside="attachments/ab/cd.png"');
    expect(html).toContain('src=""');
  });

  it("leaves an address that leaves the machine alone", () => {
    const html = dressed('<p><a href="https://jira.example/browse/OPS-3465">OPS-3465</a></p>');
    expect(html).not.toContain("data-inside");
    expect(html).toContain('href="https://jira.example/browse/OPS-3465"');
    expect(
      dressed('<p><img src="https://evil.example/p.png" alt="x" loading="lazy"></p>'),
    ).toContain('src="https://evil.example/p.png"');
  });

  it("leaves an absolute path alone, whatever the platform writes", () => {
    for (const at of [
      "C:/Users/Mario/clip.mkv",
      "/home/mario/clip.mkv",
      "//server/share/clip.mkv",
    ]) {
      expect(dressed(`<p><a href="${at}">clip</a></p>`)).not.toContain("data-inside");
    }
  });

  it("finds a bare address without being asked", () => {
    const html = dressed('<p data-at="0-23">see https://x.example/1.</p>');
    expect(html).toContain('<a href="https://x.example/1">https://x.example/1</a>.');
    expect(dressed("<p>at www.x.example</p>")).toContain('href="https://www.x.example"');
  });

  it("does not make a link out of an address already in one, or in code", () => {
    expect(dressed('<p><a href="https://a.b">https://a.b</a></p>').match(/<a /g)).toHaveLength(1);
    expect(dressed("<p><code>https://a.b</code></p>")).not.toContain("<a ");
  });

  it("turns a card for a document into a chip the view resolves", () => {
    const html = dressed('<p><a class="card" data-doc="mac0-0007">el informe</a></p>');
    expect(html).toContain('data-inside="tisty:doc/mac0-0007"');
    expect(html).toContain('alt="el informe"');
    expect(html).not.toContain("card");
  });

  it("dresses a link to a document apart from one that leaves the app", () => {
    const html = dressed('<p><a href="tisty:doc/mac0-0001">Informe</a></p>');
    expect(html).toContain('class="paper"');
    expect(dressed('<p><a href="https://ejemplo.org">Fuera</a></p>')).not.toContain("paper");
  });
});

describe("a link to a document, built with a title nobody chose carefully", () => {
  it("escapes the brackets and the backslash a title carries", () => {
    expect(docLink("mac0-0001", "Informe [ borrador")).toBe(
      String.raw`[Informe \[ borrador](tisty:doc/mac0-0001)`,
    );
    expect(docLink("mac0-0001", String.raw`a\b`)).toBe(String.raw`[a\\b](tisty:doc/mac0-0001)`);
  });

  it("does not need to escape the parentheses a title carries", () => {
    expect(docLink("mac0-0001", "Nota (borrador)")).toBe("[Nota (borrador)](tisty:doc/mac0-0001)");
  });
});

describe("what docOf makes of an address", () => {
  it("says no to anything that is not one of ours", () => {
    expect(docOf("")).toBeNull();
    expect(docOf("tisty:do")).toBeNull();
    expect(docOf("https://tisty:doc/mac0-0001")).toBeNull();
  });

  it("reads an id with nothing after the scheme as an empty one, not a missing one", () => {
    expect(docOf("tisty:doc/")).toBe("");
  });

  it("takes whatever comes after the scheme, slashes included", () => {
    expect(docOf("tisty:doc/a/b")).toBe("a/b");
  });

  it("leaves the heading a link lands on out of the document's name", () => {
    expect(docOf("tisty:doc/dev_a-0002#hoteles")).toBe("dev_a-0002");
  });
});

describe("a link the core would not follow", () => {
  it("reads as its words, with nothing to click", () => {
    const html = dressed('<p><a href="#">press me</a> after</p>');
    expect(html).toBe("<p>press me after</p>");
  });
});

describe("the link a task is copied as", () => {
  it("names the task by its title and points at its id", () => {
    expect(taskLink("01ABC", "Llamar al banco")).toBe("[Llamar al banco](tisty:task/01ABC)");
  });

  it("escapes brackets and backslashes in the title", () => {
    expect(taskLink("01ABC", "Revisar [borrador] v2")).toBe(
      String.raw`[Revisar \[borrador\] v2](tisty:task/01ABC)`,
    );
    expect(taskLink("01ABC", String.raw`a\b`)).toBe(String.raw`[a\\b](tisty:task/01ABC)`);
  });
});
