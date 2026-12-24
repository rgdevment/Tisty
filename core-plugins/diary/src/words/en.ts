import type { Refusal } from "tisty-api";

type Reasons = Readonly<Partial<Record<Refusal, string>>>;

const lost = "It could not be kept. What you wrote is still here";
const draftTooLong = "This is too long to stay as a draft. Send it before you leave";

export const en = {
  writing: "What happened today?",
  note: (most: number) => `A short note, ${most} characters at most`,
  stick: "Stick a note",
  keep: "Keep",
  lost,
  draftLost: "The draft could not be kept. Send it before you leave",
  // Where the words of Tisty would mislead here, or say nothing of what was written.
  reasons: {
    "too-big": "That is too long to keep. Take something out",
    busy: "Something else is writing this document. Try again in a moment",
    failed: lost,
    invalid: lost,
  } satisfies Reasons,
  draftReasons: {
    "too-big": draftTooLong,
    full: draftTooLong,
    // Who took the permission back knows, and needs no reminder at each pause.
    denied: "",
  } satisfies Reasons,
};
