export {
  type DayAt,
  type Diary,
  diaryAgents,
  diaryClosed,
  diaryDayWords,
  diaryLaid,
  diaryNewest,
  diaryOf,
  diaryRewrite,
  diaryStrike,
  diaryToday,
  diaryUnstick,
  type Today,
} from "./api/documents";

declare module "./core" {
  interface Filed {
    diary?: boolean;
  }
}
