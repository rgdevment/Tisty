import { triggerSaid } from "../hookWords";
import { t } from "../locales";
import { triggerIn } from "../userHooks";

export const whenRow = (body: string) => ({
  label: t("agentHookRuns"),
  value: triggerSaid(triggerIn(body)),
});
