import { dictionaryOf, sayIn, type Word } from "./words";

/** A failure that says itself in the language asked, so the app around it needs none of the studio's words. */
export class Refused extends Error {
  constructor(readonly code: Word) {
    super(code);
    this.name = "Refused";
  }

  saidIn(locale: string): string {
    return sayIn(dictionaryOf(locale))(this.code);
  }
}
