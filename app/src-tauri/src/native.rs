include!(concat!(env!("OUT_DIR"), "/locales.rs"));

fn said_in(code: &str) -> Option<Texts> {
    LOCALES
        .iter()
        .find(|(one, _, _)| *one == code)
        .map(|(_, _, said)| *said)
}

fn found(code: &str, key: &str) -> Option<&'static str> {
    let key = format!("native.{key}");
    said_in(code)?
        .binary_search_by_key(&key.as_str(), |(one, _, _)| one)
        .ok()
        .map(|at| said_in(code).map_or("", |said| said[at].1))
}

pub(crate) fn lang(locale: Option<&str>) -> &'static str {
    tisty_core::i18n::lang_of(&tisty_core::model::spoken(locale))
}

pub(crate) fn own_lang() -> &'static str {
    let chosen = tisty_core::Paths::resolve()
        .ok()
        .and_then(|paths| tisty_core::config::Config::load_or_init(&paths).ok())
        .and_then(|config| config.locale);
    lang(chosen.as_deref())
}

pub(crate) fn text(lang: &str, key: &str) -> &'static str {
    found(lang, key)
        .or_else(|| found(tisty_core::i18n::FALLBACK, key))
        .unwrap_or("")
}

pub(crate) fn with(lang: &str, key: &str, vars: &[(&str, &str)]) -> String {
    vars.iter()
        .fold(text(lang, key).to_string(), |told, (name, value)| {
            told.replace(&format!("{{{{{name}}}}}"), value)
        })
}

// Until the crates that still take a yes or no for Spanish take a code, this is the only place that says it.
pub(crate) fn is_es(lang: &str) -> bool {
    lang == "es"
}

#[cfg(test)]
#[path = "native_test.rs"]
mod tests;
