import { Refused } from "./bridge";
import { t, type Word } from "./locales";

const WHY: Readonly<Record<string, Word>> = {
  "agents-off": "whyClosed",
  locked: "whyLocked",
  changed: "whyChanged",
  unfit: "whyUnfit",
  denied: "whyDenied",
  missing: "whyMissing",
  busy: "whyBusy",
  full: "whyBusy",
  timeout: "whyLate",
};

export const whyNot = (why: unknown): string =>
  why instanceof Refused ? (why.said ?? t(WHY[why.message] ?? "whyLost")) : t("whyLost");

export const whyUnread = (why: unknown): string =>
  why instanceof Refused && why.cause === "secret" ? t("whySecret") : whyNot(why);
