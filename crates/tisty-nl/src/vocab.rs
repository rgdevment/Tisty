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

pub fn for_locale(code: &str) -> &'static Vocabulary {
    let tag = code.split(['_', '-', '.']).next().unwrap_or_default();
    let tag = tag.to_lowercase();
    LANGUAGES
        .iter()
        .find(|(known, _)| *known == tag)
        .map_or(&EN, |(_, words)| words)
}

impl Vocabulary {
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
