import { load } from "js-yaml";
import { describe, expect, it } from "vitest";
import { headerFits, scalar, skillSplit, withSkillHeader } from "../skillFront";

const SOUND = "---\nname: pr\ndescription: Opens PRs\n---\nDo it.\n";
const LONG = "word ".repeat(120).trim();

const parsed = (words: string): Record<string, unknown> => {
  const { head } = skillSplit(words);
  const inner = head.replace(/\r/g, "").split("\n").slice(1);
  const shut = inner.findIndex((one) => /^(---|\.\.\.)\s*$/.test(one));
  return load(inner.slice(0, shut).join("\n")) as Record<string, unknown>;
};

const SOUND_CASES: Record<string, { words: string; name: string; description: string }> = {
  plain: { words: SOUND, name: "pr", description: "Opens PRs" },
  "description over 500 chars": {
    words: `---\nname: pr\ndescription: ${LONG}\n---\nBody\n`,
    name: "pr",
    description: LONG,
  },
  "header over 4 KB": {
    words: `---\nname: pr\ndescription: Opens PRs\nnotes: ${"x".repeat(5000)}\n---\nBody\n`,
    name: "pr",
    description: "Opens PRs",
  },
  "folded block": {
    words: "---\nname: pr\ndescription: >\n  Opens PRs\n  and more\nlicense: MIT\n---\nBody\n",
    name: "pr",
    description: "Opens PRs and more",
  },
  "literal block": {
    words: "---\nname: pr\ndescription: |\n  Opens PRs\n  and more\n---\nBody\n",
    name: "pr",
    description: "Opens PRs\nand more",
  },
  "single quotes with a colon": {
    words: "---\nname: pr\ndescription: 'Use when: forms'\n---\nBody\n",
    name: "pr",
    description: "Use when: forms",
  },
  "double quotes with a hash": {
    words: '---\nname: pr\ndescription: "About #1 \\"it\\""\n---\nBody\n',
    name: "pr",
    description: 'About #1 "it"',
  },
  "trailing comment after a quoted value": {
    words: "---\nname: 'pr' # the name\ndescription: \"Opens PRs\" # why\n---\nBody\n",
    name: "pr",
    description: "Opens PRs",
  },
  "value starting with yes": {
    words: "---\nname: pr\ndescription: Yes please\n---\nBody\n",
    name: "pr",
    description: "Yes please",
  },
  "quoted null and digits": {
    words: "---\nname: 'null'\ndescription: '123 steps'\n---\nBody\n",
    name: "null",
    description: "123 steps",
  },
  "extra keys, a map, comments and a list": {
    words: [
      "---",
      "# who owns this",
      "name: pr",
      "allowed-tools: Bash, Read",
      "license: MIT",
      "metadata:",
      "  author: me",
      "  tags:",
      "    - a",
      "    - b",
      "tools:",
      "- one",
      "- two",
      "description: Opens PRs",
      "---",
      "Body",
      "",
    ].join("\n"),
    name: "pr",
    description: "Opens PRs",
  },
  "closing with dots": {
    words: "---\nname: pr\ndescription: Opens PRs\n...\nBody\n",
    name: "pr",
    description: "Opens PRs",
  },
  "CRLF file": {
    words: "---\r\nname: pr\r\ndescription: Opens PRs\r\nlicense: MIT\r\n---\r\nBody\r\n",
    name: "pr",
    description: "Opens PRs",
  },
  "body that starts with a rule": {
    words: "---\nname: pr\ndescription: Opens PRs\n---\n---\nMore\n",
    name: "pr",
    description: "Opens PRs",
  },
  "no body at all": {
    words: "---\nname: pr\ndescription: Opens PRs\n---",
    name: "pr",
    description: "Opens PRs",
  },
  BOM: {
    words: "﻿---\nname: pr\ndescription: Opens PRs\n---\nBody\n",
    name: "pr",
    description: "Opens PRs",
  },
};

const OTHER_LINES = (words: string): string[] =>
  skillSplit(words)
    .head.split("\n")
    .filter((one) => !/^(name|description):/.test(one));

describe("splitting a skill's own header from its words", () => {
  for (const [title, one] of Object.entries(SOUND_CASES)) {
    it(`reads a sound header and puts it back whole: ${title}`, () => {
      const split = skillSplit(one.words);
      expect(split.trouble).toBeNull();
      expect(split.header).toEqual({ name: one.name, description: one.description });
      expect(split.head).not.toBe("");
      expect(split.head + split.body).toBe(one.words);
      expect(withSkillHeader(one.words, split.header)).toBe(one.words);
    });
  }

  it("keeps a body that starts with a rule out of the header", () => {
    const split = skillSplit(SOUND_CASES["body that starts with a rule"].words);
    expect(split.body).toBe("---\nMore\n");
  });

  it("ends the head with a line break only when the file has one there", () => {
    expect(skillSplit(SOUND_CASES["no body at all"].words).head.endsWith("\n")).toBe(false);
    expect(skillSplit(SOUND).head.endsWith("\n")).toBe(true);
  });

  it("calls a file without a first --- line missing, and keeps all of it as the body", () => {
    for (const words of ["", "Do it.\n", "name: pr\n---\n", "\n---\nname: pr\n---\n"]) {
      const split = skillSplit(words);
      expect(split.trouble).toBe("missing");
      expect(split.head).toBe("");
      expect(split.body).toBe(words);
    }
  });

  it("calls a header with no closing line unclosed", () => {
    const words = "---\nname: pr\ndescription: Opens PRs\nDo it.\n";
    const split = skillSplit(words);
    expect(split.trouble).toBe("unclosed");
    expect(split.head).toBe("");
    expect(split.body).toBe(words);
  });

  it("calls an empty block lacking", () => {
    const split = skillSplit("---\n---\nBody\n");
    expect(split.trouble).toBe("lacks");
    expect(split.head).toBe("");
    expect(split.header).toEqual({ name: "", description: "" });
  });

  it("calls a header lacking when the name or description is absent or empty", () => {
    for (const inner of [
      "name: pr",
      "description: Opens PRs",
      "name:\ndescription: Opens PRs",
      "name: pr\ndescription: >\n",
    ]) {
      const words = `---\n${inner}\n---\nBody\n`;
      const split = skillSplit(words);
      expect(split.trouble, inner).toBe("lacks");
      expect(split.head, inner).toBe("");
      expect(split.head + split.body, inner).toBe(words);
    }
  });

  it("calls a header unread when YAML would not read its structure", () => {
    const cases = [
      "name: pr\ndescription: a: b",
      "name: pr\nname: other\ndescription: Opens PRs",
      "name: pr\nName: other\ndescription: Opens PRs",
      "name: pr\n\tdescription: Opens PRs",
      "name: pr\ndescription:\n  - one\n  - two",
      "name: pr\ndescription: 'never closed",
      "name: pr\nthis is not a key line\ndescription: Opens PRs",
      "name: pr\ndescription: @here",
      "name: pr\ndescription: Opens PRs # and more",
      "name: pr\ndescription: , Opens PRs",
    ];
    for (const inner of cases) {
      const words = `---\n${inner}\n---\nBody\n`;
      const split = skillSplit(words);
      expect(split.trouble, inner).toBe("unread");
      expect(split.head, inner).toBe("");
      expect(split.body, inner).toBe(words);
    }
  });

  it("reads a # inside a word as part of the value", () => {
    const split = skillSplit("---\nname: pr\ndescription: C# and F#\n---\nBody\n");
    expect(split.trouble).toBeNull();
    expect(split.header.description).toBe("C# and F#");
  });

  it("offers what it can guess from an unread header", () => {
    const split = skillSplit("---\nname: pr\ndescription: a: b\n---\nBody\n");
    expect(split.header.name).toBe("pr");
    expect(split.header.description).toBe("a: b");
  });
});

describe("a header YAML reads the same as the split", () => {
  for (const [title, one] of Object.entries(SOUND_CASES)) {
    it(`agrees with js-yaml: ${title}`, () => {
      if (title === "BOM" || title === "no body at all") return;
      const yaml = parsed(one.words);
      expect(yaml.name).toBe(one.name);
      expect(String(yaml.description).trim()).toBe(one.description);
    });
  }
});

describe("changing a skill's name and description", () => {
  const CHANGED = { name: "review", description: "Checks: a PR's #1 'thing'" };

  for (const [title, one] of Object.entries(SOUND_CASES)) {
    it(`rewrites only those two entries and leaves the rest byte for byte: ${title}`, () => {
      const made = withSkillHeader(one.words, CHANGED);
      const split = skillSplit(made);
      expect(split.trouble).toBeNull();
      expect(split.header).toEqual(CHANGED);
      expect(split.body).toBe(skillSplit(one.words).body);
      const before = OTHER_LINES(one.words);
      const after = OTHER_LINES(made);
      if (!/^description: [>|]/m.test(one.words)) expect(after).toEqual(before);
      else for (const line of before.filter((x) => !/^ {2}/.test(x))) expect(after).toContain(line);
      expect(made.includes("\r\n")).toBe(one.words.includes("\r\n"));
    });

    it(`gives a header js-yaml reads with the new values and the other keys: ${title}`, () => {
      if (title === "BOM") return;
      const made = withSkillHeader(one.words, CHANGED);
      const yaml = parsed(made);
      const old = parsed(one.words);
      expect(yaml.name).toBe(CHANGED.name);
      expect(String(yaml.description).trim()).toBe(CHANGED.description);
      for (const key of Object.keys(old).filter((k) => k !== "name" && k !== "description"))
        expect(yaml[key], key).toEqual(old[key]);
      expect(Object.keys(yaml).sort()).toEqual(Object.keys(old).sort());
    });
  }

  it("changes a quoted name in place and keeps the key as it was written", () => {
    const words = '---\n"name": pr\ndescription: Opens PRs\n---\nBody\n';
    expect(withSkillHeader(words, { name: "ship", description: "Opens PRs" })).toBe(
      '---\n"name": ship\ndescription: Opens PRs\n---\nBody\n',
    );
  });

  it("replaces a whole block scalar with one line", () => {
    const words =
      "---\nname: pr\ndescription: >\n  Opens PRs\n  and more\nlicense: MIT\n---\nBody\n";
    expect(withSkillHeader(words, { name: "pr", description: "Short" })).toBe(
      "---\nname: pr\ndescription: Short\nlicense: MIT\n---\nBody\n",
    );
  });

  it("changes a description over 500 characters without cutting it", () => {
    const words = SOUND_CASES["description over 500 chars"].words;
    const made = withSkillHeader(words, { name: "pr", description: `${LONG} more` });
    expect(skillSplit(made).header.description).toBe(`${LONG} more`);
  });

  it("inserts the missing keys at the top of a header that lacks them", () => {
    const words = "---\nlicense: MIT\n---\nBody\n";
    const made = withSkillHeader(words, { name: "pr", description: "Opens PRs" });
    expect(made).toBe("---\nname: pr\ndescription: Opens PRs\nlicense: MIT\n---\nBody\n");
    expect(skillSplit(made).trouble).toBeNull();
  });

  it("fills only the empty one of a header that lacks one key", () => {
    const words = "---\nname: pr\nlicense: MIT\n---\nBody\n";
    const made = withSkillHeader(words, { name: "pr", description: "Opens PRs" });
    expect(made).toBe("---\ndescription: Opens PRs\nname: pr\nlicense: MIT\n---\nBody\n");
  });

  it("fills an empty block", () => {
    const made = withSkillHeader("---\n---\nBody\n", { name: "pr", description: "Opens PRs" });
    expect(made).toBe("---\nname: pr\ndescription: Opens PRs\n---\nBody\n");
  });

  it("keeps CRLF when it inserts into a header that lacks keys", () => {
    const words = "---\r\nlicense: MIT\r\n---\r\nBody\r\n";
    const made = withSkillHeader(words, { name: "pr", description: "Opens PRs" });
    expect(made).toBe(
      "---\r\nname: pr\r\ndescription: Opens PRs\r\nlicense: MIT\r\n---\r\nBody\r\n",
    );
  });

  it("puts a new header before a file that has none and keeps every old line", () => {
    const words = "# Notes\nDo it.\n";
    const made = withSkillHeader(words, { name: "pr", description: "Opens PRs" });
    expect(made).toBe(`---\nname: pr\ndescription: Opens PRs\n---\n${words}`);
    expect(skillSplit(made).body).toBe(words);
  });

  it("puts a new header before a file that has none, in CRLF when the file is CRLF", () => {
    const words = "# Notes\r\nDo it.\r\n";
    const made = withSkillHeader(words, { name: "pr", description: "Opens PRs" });
    expect(made).toBe(`---\r\nname: pr\r\ndescription: Opens PRs\r\n---\r\n${words}`);
  });

  it("puts a new header before an unclosed one and keeps all of it", () => {
    const words = "---\nname: pr\nDo it.\n";
    const made = withSkillHeader(words, { name: "pr", description: "Opens PRs" });
    expect(made).toBe(`---\nname: pr\ndescription: Opens PRs\n---\n${words}`);
    expect(skillSplit(made).trouble).toBeNull();
  });

  it("repairs an unread header where it stands and keeps every other line", () => {
    for (const inner of [
      "name: pr\ndescription: a: b",
      "name: pr\nname: other\ndescription: Opens PRs",
      "name: pr\nName: other\ndescription: Opens PRs",
      "name: pr\n\tdescription: Opens PRs",
    ]) {
      const words = `---\n${inner}\n---\nBody\n`;
      const made = withSkillHeader(words, { name: "pr", description: "Opens PRs" });
      expect(
        made.split("\n").filter((one) => one === "---"),
        inner,
      ).toHaveLength(2);
      expect(made.endsWith("\n---\nBody\n"), inner).toBe(true);
      expect(made, inner).toContain("description: Opens PRs");
    }
  });

  it("gives a header js-yaml reads for every awkward value", () => {
    const values = [
      "yes",
      "null",
      "123",
      "2026-11-30",
      "a: b",
      "- x",
      "it's",
      'say "hi"',
      "back\\slash",
    ];
    for (const value of values) {
      const made = withSkillHeader(SOUND, { name: "pr", description: value });
      expect(parsed(made).description, value).toBe(value);
    }
  });
});

describe("a value written as a YAML scalar", () => {
  const cases: [string, string][] = [
    ["Plain words", "Plain words"],
    ["Árbol de pasos", "Árbol de pasos"],
    ["Use when: forms", "'Use when: forms'"],
    ["About #1", "'About #1'"],
    ['It\'s "it"', "'It''s \"it\"'"],
    ["a\\b", "'a\\b'"],
    ["- list", "'- list'"],
    ["two\nlines  here", "two lines here"],
    ["yes", "'yes'"],
    ["No", "'No'"],
    ["null", "'null'"],
    ["~", "'~'"],
    ["123", "'123'"],
    ["1.5", "'1.5'"],
    ["0x1F", "'0x1F'"],
    [".inf", "'.inf'"],
    ["2026-11-30", "'2026-11-30'"],
    ["", "''"],
    ["it's done", "'it''s done'"],
    ["Yes please", "Yes please"],
    ["Ⅷ steps", "Ⅷ steps"],
    ["Ünico", "Ünico"],
    ["Fills forms and checks them", "Fills forms and checks them"],
  ];
  for (const [said, written] of cases)
    it(`writes ${JSON.stringify(said)} as ${written}`, () => {
      expect(scalar(said)).toBe(written);
    });
});

describe("whether a header can be kept", () => {
  it("needs a name that fits and a description with words", () => {
    expect(headerFits({ name: "pr", description: "Opens PRs" })).toBe(true);
    expect(headerFits({ name: "pr", description: "  " })).toBe(false);
    expect(headerFits({ name: "", description: "Opens PRs" })).toBe(false);
    expect(headerFits({ name: "Has Spaces", description: "Opens PRs" })).toBe(false);
  });
});

describe("a blank value", () => {
  it("lacks even when it is quoted", () => {
    const split = skillSplit('---\nname: pr\ndescription: "  "\n---\nDo it.\n');
    expect(split.trouble).toBe("lacks");
    expect(split.head).toBe("");
  });
});

describe("mending an unread header where it stands", () => {
  const fences = (words: string) => words.split(/\r?\n/).filter((one) => one === "---").length;

  it("quotes a broken description in place and puts no second block on top", () => {
    const body =
      "---\nname: app-test\ndescription: away from the desktop: a clean VM (`tvm`)\n---\nBody\n";
    const made = withSkillHeader(body, skillSplit(body).header);
    expect(fences(made)).toBe(2);
    expect(made.endsWith("\n---\nBody\n")).toBe(true);
    expect(made).toContain("description: 'away from the desktop: a clean VM (`tvm`)'");
    const split = skillSplit(made);
    expect(split.trouble).toBeNull();
    expect(split.header.name).toBe("app-test");
    expect(split.body).toBe("Body\n");
  });

  it("keeps a line it cannot read and puts nothing on top", () => {
    const body = "---\nname: pr\nallowed tools Bash\ndescription: opens: a PR\n---\nBody\n";
    const made = withSkillHeader(body, skillSplit(body).header);
    expect(made).toBe("---\nname: pr\nallowed tools Bash\ndescription: 'opens: a PR'\n---\nBody\n");
  });

  it("keeps CRLF endings", () => {
    const body = "---\r\nname: pr\r\ndescription: opens: a PR\r\n---\r\nBody\r\n";
    const made = withSkillHeader(body, skillSplit(body).header);
    expect(made).toBe("---\r\nname: pr\r\ndescription: 'opens: a PR'\r\n---\r\nBody\r\n");
  });
});

describe("repairing a header that says a key twice", () => {
  it("keeps one of each and leaves the rest of the block", () => {
    const words =
      "---\nname: a\ndescription: x: y\nallowed-tools: Bash\ndescription: z\n---\nBody\n";
    const made = withSkillHeader(words, { name: "a", description: "x: y" });
    expect(made).toBe("---\nname: a\ndescription: 'x: y'\nallowed-tools: Bash\n---\nBody\n");
    expect(skillSplit(made).trouble).toBeNull();
  });

  it("takes a block scalar whole even across a blank line", () => {
    const words = "---\n\tbad: 1\nname: a\ndescription: |\n  one\n\n  two\n---\nBody\n";
    const made = withSkillHeader(words, { name: "a", description: "one two" });
    expect(made).toBe("---\n\tbad: 1\nname: a\ndescription: one two\n---\nBody\n");
  });
});
