use std::sync::LazyLock;

use tisty_core::Priority;
use tisty_core::model::Unit;

pub struct Vocabulary {
    pub today: &'static [&'static str],
    pub tomorrow: &'static [&'static str],
    pub day_after: &'static [&'static str],
    pub spelled_day: &'static [&'static str],
    pub weekdays: [&'static [&'static str]; 7],
    pub months: [&'static [&'static str]; 12],
    pub next: &'static [&'static str],
    pub article: &'static [&'static str],
    pub date_prep: &'static [&'static str],
    pub deadline_prep: &'static [&'static str],
    pub ends_prep: &'static [&'static str],
    pub time_prep: &'static [&'static str],
    pub clock_prep: &'static [&'static str],
    pub past_prep: &'static [&'static str],
    pub day_part: &'static [&'static str],
    pub pm_part: &'static [&'static str],
    pub night_part: &'static [&'static str],
    pub part_prep: &'static [&'static str],
    pub linker: &'static [&'static str],
    pub genitive: &'static [&'static str],
    pub loose_ends: &'static [&'static str],
    pub idioms: &'static [&'static str],
    pub noon: &'static [&'static str],
    pub in_prep: &'static [&'static str],
    pub spans_prep: &'static [&'static str],
    pub days_unit: &'static [&'static str],
    pub weeks_unit: &'static [&'static str],
    pub months_unit: &'static [&'static str],
    pub years_unit: &'static [&'static str],
    pub every: &'static [&'static [&'static str]],
    pub cadences: &'static [(&'static [&'static str], Unit)],
    pub one: &'static [&'static str],
    pub this_week: &'static [&'static [&'static str]],
    pub next_week: &'static [&'static [&'static str]],
    pub next_month: &'static [&'static [&'static str]],
    pub first: &'static [&'static str],
    pub end_of_month: &'static [&'static [&'static str]],
    pub weekend: &'static [&'static [&'static str]],
    pub priorities: [&'static [&'static str]; 5],
    pub plural_endings: &'static [&'static str],
    pub ordinal_endings: &'static [&'static str],
    pub am: &'static [&'static str],
    pub pm: &'static [&'static str],
}

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

const WEEKDAYS: [&str; 7] = [
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

const PRIORITIES: [&str; 5] = ["do", "decide", "delegate", "minor", "unset"];

const CADENCES: [(&str, Unit); 4] = [
    ("day", Unit::Day),
    ("week", Unit::Week),
    ("month", Unit::Month),
    ("year", Unit::Year),
];

static VOCABULARIES: LazyLock<Vec<(&'static str, Vocabulary)>> = LazyLock::new(|| {
    LOCALES
        .iter()
        .map(|(code, _, texts)| (*code, Vocabulary::from_texts(texts)))
        .collect()
});

pub fn for_locale(code: &str) -> &'static Vocabulary {
    let wanted = tisty_core::i18n::lang_of(code);
    VOCABULARIES
        .iter()
        .find(|(known, _)| *known == wanted)
        .map_or(&VOCABULARIES[0].1, |(_, words)| words)
}

struct Said(Texts);

impl Said {
    fn text(&self, key: &str) -> &'static str {
        let key = format!("nl.{key}");
        match self
            .0
            .binary_search_by_key(&key.as_str(), |(one, _, _)| one)
        {
            Ok(at) => self.0[at].1,
            Err(_) => panic!("locales/en/shell/nl.json: «{key}» is missing"),
        }
    }

    fn words(&self, key: &str) -> &'static [&'static str] {
        let words = self
            .text(key)
            .split(',')
            .map(str::trim)
            .filter(|word| !word.is_empty())
            .collect();
        Box::leak::<'static>(Vec::into_boxed_slice(words))
    }

    fn phrases(&self, key: &str) -> &'static [&'static [&'static str]] {
        let phrases = self
            .words(key)
            .iter()
            .map(|phrase| {
                let words: Vec<&'static str> = phrase.split_whitespace().collect();
                &*Box::leak(words.into_boxed_slice())
            })
            .collect();
        Box::leak(Vec::into_boxed_slice(phrases))
    }

    fn each<const N: usize>(&self, group: &str, keys: [&str; N]) -> [&'static [&'static str]; N] {
        keys.map(|key| self.words(&format!("{group}.{key}")))
    }
}

impl Vocabulary {
    fn from_texts(texts: Texts) -> Self {
        let said = Said(texts);
        let w = |key: &str| said.words(key);
        let p = |key: &str| said.phrases(key);
        Self {
            today: w("today"),
            tomorrow: w("tomorrow"),
            day_after: w("day_after"),
            spelled_day: w("spelled_day"),
            weekdays: said.each("weekdays", WEEKDAYS),
            months: said.each("months", MONTHS),
            next: w("next"),
            article: w("article"),
            date_prep: w("date_prep"),
            deadline_prep: w("deadline_prep"),
            ends_prep: w("ends_prep"),
            time_prep: w("time_prep"),
            clock_prep: w("clock_prep"),
            past_prep: w("past_prep"),
            day_part: w("day_part"),
            pm_part: w("pm_part"),
            night_part: w("night_part"),
            part_prep: w("part_prep"),
            linker: w("linker"),
            genitive: w("genitive"),
            loose_ends: w("loose_ends"),
            idioms: w("idioms"),
            noon: w("noon"),
            in_prep: w("in_prep"),
            spans_prep: w("spans_prep"),
            days_unit: w("days_unit"),
            weeks_unit: w("weeks_unit"),
            months_unit: w("months_unit"),
            years_unit: w("years_unit"),
            every: p("every"),
            cadences: Box::leak(Box::new(
                CADENCES.map(|(key, unit)| (w(&format!("cadences.{key}")), unit)),
            )),
            one: w("one"),
            this_week: p("this_week"),
            next_week: p("next_week"),
            next_month: p("next_month"),
            first: w("first"),
            end_of_month: p("end_of_month"),
            weekend: p("weekend"),
            priorities: said.each("priorities", PRIORITIES),
            plural_endings: w("plural_endings"),
            ordinal_endings: w("ordinal_endings"),
            am: w("am"),
            pm: w("pm"),
        }
    }

    pub fn weekday_index(&self, word: &str) -> Option<usize> {
        self.weekdays.iter().position(|w| w.contains(&word))
    }

    pub fn spoken(&self, p: Priority) -> &'static str {
        let placed = [
            Priority::Do,
            Priority::Decide,
            Priority::Delegate,
            Priority::Minor,
            Priority::Unset,
        ];
        placed
            .iter()
            .position(|one| *one == p)
            .and_then(|i| self.priorities[i].first().copied())
            .unwrap_or("")
    }

    pub fn priority(&self, word: &str) -> Option<Priority> {
        let lower = word.to_lowercase();
        let placed = [
            Priority::Do,
            Priority::Decide,
            Priority::Delegate,
            Priority::Minor,
            Priority::Unset,
        ];
        self.priorities
            .iter()
            .position(|names| names.contains(&lower.as_str()))
            .map(|i| placed[i])
    }

    pub fn month_index(&self, word: &str) -> Option<u8> {
        self.months
            .iter()
            .position(|m| m.contains(&word))
            .map(|i| i as u8 + 1)
    }
}
