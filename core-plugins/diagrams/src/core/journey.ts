const JOURNEY = /(?:^|\n)\s*journey\s*(?:\r?\n|$)/;
const TASK =
  /^(\s*)(?!title\b|section\b|accTitle\b|accDescr\b|%%)([^:\n]+?)(\s*:\s*\d+\s*(?::.*)?)$/;
const ACROSS = 18;

const broken = (name: string): string =>
  name
    .split(/\s+/)
    .reduce<string[]>((lines, word) => {
      const last = lines[lines.length - 1];
      if (last !== undefined && `${last} ${word}`.length <= ACROSS)
        lines[lines.length - 1] = `${last} ${word}`;
      else lines.push(word);
      return lines;
    }, [])
    .join("<br>");

// Mermaid breaks a step's name by itself only where it writes HTML, which a picture shown alone may not hold.
export const stepsBroken = (source: string): string =>
  JOURNEY.test(source)
    ? source
        .split("\n")
        .map((line) =>
          line.replace(
            TASK,
            (_, before: string, name: string, after: string) => `${before}${broken(name)}${after}`,
          ),
        )
        .join("\n")
    : source;
