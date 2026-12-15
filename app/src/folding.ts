const ACCENTS = /[̀-ͯ]/g;
// Only the width forms take NFKC, which would also read `①` as `1`.
const WIDTH_FORMS = /[　！-￮]/u;
const KANA = /^[぀-ヿ]$/u;
const DAKUTEN = /^[゙゚]$/u;

export const unaccented = (text: string): string =>
  text.toLowerCase().normalize("NFD").replace(ACCENTS, "");

const voiced = (kana: string, mark: string): string | null => {
  if (!KANA.test(kana) || !DAKUTEN.test(mark)) return null;
  const joined = (kana + mark).normalize("NFC");
  return [...joined].length === 1 ? joined : null;
};

const joinedOnto = (chunks: string[], letters: string): boolean => {
  const last = chunks[chunks.length - 1] ?? "";
  const kana = voiced(last.slice(-1), letters);
  if (kana) chunks[chunks.length - 1] = last.slice(0, -1) + kana;
  return kana !== null;
};

const foldedLetter = (one: string): string => {
  const chunks: string[] = [];
  for (const letter of unaccented(WIDTH_FORMS.test(one) ? one.normalize("NFKC") : one))
    if (!joinedOnto(chunks, letter)) chunks.push(letter);
  return chunks.join("");
};

/** `took` hears each piece the text grows by and where in the text it began. */
export const foldWith = (text: string, took?: (letters: string, at: number) => void): string => {
  const chunks: string[] = [];
  let at = 0;
  for (const one of text) {
    const letters = foldedLetter(one);
    if (letters && !joinedOnto(chunks, letters)) {
      chunks.push(letters);
      took?.(letters, at);
    }
    at += one.length;
  }
  return chunks.join("");
};

export const folded = (text: string): string => foldWith(text);
