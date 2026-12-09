import { t } from "../locales";
import { costSaid, meterFor, unseenSaid, useSkillMeters, usesSaid } from "../skillMeter";
import { LinkedFact } from "./AgentCardParts";

export default function SkillUse({ name }: Readonly<{ name: string }>) {
  const { on, meters } = useSkillMeters();
  const meter = on === true ? meterFor(meters, name) : undefined;
  if (!meter) return null;
  const unseen = unseenSaid(meter);
  return (
    <>
      <LinkedFact label={t("skillUseLabel")} value={usesSaid(meter)}>
        {unseen && <span className="basis-full text-soft">{unseen}</span>}
      </LinkedFact>
      <LinkedFact label={t("skillCostLabel")} value={costSaid(meter)} />
    </>
  );
}
