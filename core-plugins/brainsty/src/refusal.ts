import { t } from "./locales";

// Tisty sends its own words with a refusal; what comes without them is told in the view's.
export const saidPlainly = (problem: unknown): string => {
  const said = (problem as { said?: unknown } | null | undefined)?.said;
  return typeof said === "string" ? said : t("brainstyFailed");
};
