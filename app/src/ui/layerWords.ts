import type { RecordStage, StepStage } from "../layered";
import { t } from "../locales";

const STEP_WORD = {
  todo: "layerStageTodo",
  doing: "layerStageDoing",
  done: "layerStageDone",
  said: "layerStageSaid",
  discarded: "layerStageDiscarded",
} as const satisfies Record<StepStage, string>;

const RECORD_WORD = {
  open: "layerRecordOpen",
  failed: "layerRecordFailed",
  fixed: "layerRecordFixed",
  merged: "layerRecordMerged",
  solved: "layerRecordSolved",
  discarded: "layerRecordDiscarded",
} as const satisfies Record<RecordStage, string>;

export const stepStageWord = (stage: StepStage): string => t(STEP_WORD[stage]);

export const recordStageWord = (stage: RecordStage): string => t(RECORD_WORD[stage]);

export const RECORD_HUE: Record<RecordStage, string> = {
  open: "text-accent bg-accent/10",
  failed: "text-hue-red bg-hue-red/10",
  fixed: "text-hue-orange bg-hue-orange/10",
  merged: "text-hue-purple bg-hue-purple/10",
  solved: "text-hue-green bg-hue-green/10",
  discarded: "text-hue-gray bg-hue-gray/10",
};
