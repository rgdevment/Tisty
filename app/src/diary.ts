export {
  type DayAt,
  type Diary,
  diaryAgents,
  diaryClosed,
  diaryDayWords,
  diaryFileIdea,
  diaryLaid,
  diaryNewest,
  diaryOf,
  diaryRewrite,
  diaryStick,
  diaryStrike,
  diaryToday,
  diaryUnstick,
  diaryWrite,
  IDEA_AT_MOST,
  type Today,
} from "./api/documents";

declare module "./core" {
  interface Filed {
    diary?: boolean;
  }
}
