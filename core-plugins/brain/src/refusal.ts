import { t } from "./locales";

export const saidPlainly = (problem: unknown): string => {
  const said = (problem as { said?: unknown } | null | undefined)?.said;
  return typeof said === "string" ? said : t("brainstyFailed");
};
