use tisty_core::i18n::{FALLBACK, languages};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lang(&'static str);

impl Default for Lang {
    fn default() -> Self {
        Self(FALLBACK)
    }
}

impl Lang {
    pub fn detect(configured: Option<&str>) -> Self {
        Self::choose(configured, machine().as_deref())
    }

    fn choose(configured: Option<&str>, machine: Option<&str>) -> Self {
        configured
            .or(machine)
            .map_or_else(Self::default, Self::from_code)
    }

    pub fn from_code(code: &str) -> Self {
        Self(tisty_core::i18n::lang_of(code))
    }

    pub fn known(code: &str) -> Option<Self> {
        tisty_core::i18n::known(code).map(Self)
    }

    pub fn every() -> impl Iterator<Item = Self> {
        languages().map(Self)
    }

    pub fn get(self, key: &str) -> &'static str {
        tisty_core::i18n::found(self.0, &format!("cli.{key}")).unwrap_or("⟨?⟩")
    }

    pub fn fill(self, key: &str, args: &[(&str, &str)]) -> String {
        tisty_core::i18n::filled(self.get(key), args)
    }
}

fn machine() -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|k| std::env::var(k).ok())
        .or_else(system)
}

fn system() -> Option<String> {
    first_spoken(preferred_languages())
}

fn first_spoken(preferred: Vec<String>) -> Option<String> {
    preferred
        .into_iter()
        .find(|code| Lang::known(code).is_some())
}

#[cfg(any(windows, target_os = "macos"))]
fn preferred_languages() -> Vec<String> {
    sys_locale::get_locales().collect()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn preferred_languages() -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
#[path = "i18n_test.rs"]
mod tests;
