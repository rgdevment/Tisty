type Table = &'static [(&'static str, &'static str)];

const EN: Table = &[
    ("quit", "Quit Tisty"),
    ("edit", "Edit"),
    ("windowMenu", "Window"),
    ("help", "Help"),
    ("pastePlain", "Paste and Match Style"),
    ("wholeDoc", "Edit the whole document"),
    ("helpGuide", "Tisty Markdown guide"),
    ("copy", "copy"),
    ("show", "Open Tisty"),
    ("capture", "Capture…"),
    ("due", "Reminder"),
    ("missed", "{n} reminders while you were away"),
    ("otherVersion", "other version"),
    (
        "behindSaid",
        "A newer Tisty updated your data.\n\nUpdate this one so the two agree again: opening it with this version would lose work.",
    ),
    ("behindBy", "\n\nThe machine «{name}» wrote it."),
    (
        "behindStore",
        " This Tisty came from the Microsoft Store: if another Tisty installed some other way runs on this computer, that one did. Update this one from the Store, or keep using the other.",
    ),
    (
        "behindHow",
        "\n\nThis copy is updated by whoever installed it, not by Tisty.",
    ),
    ("behindYes", "Update"),
    ("behindNo", "Close"),
    (
        "notMoved",
        "Tisty could not move your data out of AppData, so it stayed closed rather than risk the copy you already had. Nothing was lost.\n\nClose any other Tisty that is open and start it again. If it keeps happening, this is what the computer answered: ",
    ),
];

const ES: Table = &[
    ("quit", "Salir de Tisty"),
    ("edit", "Edición"),
    ("windowMenu", "Ventana"),
    ("help", "Ayuda"),
    ("pastePlain", "Pegar sin formato"),
    ("wholeDoc", "Editar todo el documento"),
    ("helpGuide", "Guía de Tisty Markdown"),
    ("copy", "copia"),
    ("show", "Abrir Tisty"),
    ("capture", "Capturar…"),
    ("due", "Recordatorio"),
    ("missed", "{n} recordatorios mientras no estabas"),
    ("otherVersion", "otra versión"),
    (
        "behindSaid",
        "Una versión más nueva de Tisty actualizó tus datos.\n\nActualiza este Tisty para que los dos vuelvan a entenderse: abrirlos con esta versión perdería trabajo.",
    ),
    ("behindBy", "\n\nLa escribió la máquina «{name}»."),
    (
        "behindStore",
        " Este Tisty es el de Microsoft Store: si en este equipo hay otro Tisty instalado de otra forma, fue ese. Actualiza este desde la Store, o sigue con el otro.",
    ),
    (
        "behindHow",
        "\n\nEsta copia la actualiza quien la instaló, no Tisty.",
    ),
    ("behindYes", "Actualizar"),
    ("behindNo", "Cerrar"),
    (
        "notMoved",
        "Tisty no pudo mover tus datos fuera de AppData, así que no abrió para no arriesgar la copia que ya tenías. Nada se perdió.\n\nCierra cualquier otro Tisty que esté abierto y vuelve a abrirlo. Si sigue pasando, esto es lo que respondió el equipo: ",
    ),
];

const TABLES: &[(&str, Table)] = &[("en", EN), ("es", ES)];

const FALLBACK: &str = "en";

fn table(lang: &str) -> Option<Table> {
    TABLES
        .iter()
        .find(|(code, _)| *code == lang)
        .map(|(_, table)| *table)
}

pub(crate) fn lang(locale: Option<&str>) -> &'static str {
    let spoken = tisty_core::model::spoken(locale).to_lowercase();
    let code = spoken
        .split(|c: char| !c.is_ascii_alphabetic())
        .next()
        .unwrap_or_default();
    TABLES
        .iter()
        .map(|(known, _)| *known)
        .find(|known| *known == code)
        .unwrap_or(FALLBACK)
}

pub(crate) fn own_lang() -> &'static str {
    let chosen = tisty_core::Paths::resolve()
        .ok()
        .and_then(|paths| tisty_core::config::Config::load_or_init(&paths).ok())
        .and_then(|config| config.locale);
    lang(chosen.as_deref())
}

pub(crate) fn text(lang: &str, key: &str) -> &'static str {
    let find = |table: Table| table.iter().find(|(name, _)| *name == key).map(|(_, v)| *v);
    table(lang)
        .and_then(find)
        .or_else(|| table(FALLBACK).and_then(find))
        .unwrap_or("")
}

// Until the crates that still take a yes or no for Spanish take a code, this is the only place that says it.
pub(crate) fn is_es(lang: &str) -> bool {
    lang == "es"
}

#[cfg(test)]
#[path = "native_test.rs"]
mod tests;
