use std::cell::RefCell;
use std::sync::OnceLock;
use std::sync::mpsc::{Sender, channel};

use tauri::{AppHandle, WebviewWindow};
use windows::Win32::Globalization::{
    GetUserDefaultLocaleName, ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    IEnumString,
};
use windows::core::{HSTRING, PWSTR};

use crate::platform::{Current, Spelling};
use crate::spelling::Spelled;

const LOCALE_NAME_MAX_LENGTH: usize = 85;

type Job = Box<dyn FnOnce() + Send>;

// Loading a language's dictionary takes a fifth of a second, so one thread keeps the speller between right-clicks.
static SPELLER: OnceLock<Option<Sender<Job>>> = OnceLock::new();

thread_local! {
    static HELD: RefCell<Option<(Option<String>, ISpellChecker)>> = const { RefCell::new(None) };
}

impl Spelling for Current {
    #[allow(unsafe_code)]
    fn run_there(&self, _app: &AppHandle, job: impl FnOnce() + Send + 'static) -> Option<()> {
        let speller = SPELLER.get_or_init(|| {
            let (tx, rx) = channel::<Job>();
            std::thread::Builder::new()
                .name("speller".into())
                .spawn(move || {
                    // SAFETY: this thread joins the free-threaded apartment once and holds every speller object for life.
                    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                    for job in rx {
                        job();
                    }
                })
                .ok()
                .map(|_| tx)
        });
        speller.as_ref()?.send(Box::new(job)).ok()
    }

    #[allow(unsafe_code)]
    fn spelled(&self, word: &str, asked: Option<&str>) -> Spelled {
        let Some(checker) = checker(asked) else {
            return Spelled::default();
        };
        let said = HSTRING::from(word);
        // SAFETY: the checker and the string outlive every call, and each answer is an owned interface.
        unsafe {
            let Ok(errors) = checker.Check(&said) else {
                return Spelled::default();
            };
            let mut first = None;
            if errors.Next(&raw mut first).is_err() || first.is_none() {
                return Spelled::default();
            }
            let guesses = checker
                .Suggest(&said)
                .map(|listed| read(&listed))
                .unwrap_or_default();
            Spelled {
                wrong: true,
                guesses,
            }
        }
    }

    #[allow(unsafe_code)]
    fn learned(&self, word: &str, asked: Option<&str>) -> bool {
        // SAFETY: Add takes a string that lives through the call and keeps a copy of its own.
        checker(asked).is_some_and(|checker| unsafe { checker.Add(&HSTRING::from(word)).is_ok() })
    }

    fn proofread(&self, _window: &WebviewWindow) {}
}

#[allow(unsafe_code)]
fn read(listed: &IEnumString) -> Vec<String> {
    let mut found = Vec::new();
    loop {
        let mut one = [PWSTR::null()];
        let mut fetched = 0u32;
        // SAFETY: one slot is offered with its count; a filled slot is a CoTaskMem string the caller frees once.
        unsafe {
            if listed.Next(&mut one, Some(&raw mut fetched)).is_err() || fetched == 0 {
                return found;
            }
            if let Ok(word) = one[0].to_string() {
                found.push(word);
            }
            CoTaskMemFree(Some(one[0].0 as *const _));
        }
    }
}

#[allow(unsafe_code)]
fn own_locale() -> Option<String> {
    let mut name = [0u16; LOCALE_NAME_MAX_LENGTH];
    // SAFETY: the buffer is LOCALE_NAME_MAX_LENGTH long, the most the call writes.
    let len = unsafe { GetUserDefaultLocaleName(&mut name) };
    let len = usize::try_from(len).ok()?.checked_sub(1)?;
    String::from_utf16(&name[..len]).ok()
}

fn checker(asked: Option<&str>) -> Option<ISpellChecker> {
    HELD.with_borrow_mut(|held| {
        if let Some((tongue, one)) = held.as_ref()
            && tongue.as_deref() == asked
        {
            return Some(one.clone());
        }
        let made = made_checker(asked)?;
        *held = Some((asked.map(str::to_owned), made.clone()));
        Some(made)
    })
}

#[allow(unsafe_code)]
fn made_checker(asked: Option<&str>) -> Option<ISpellChecker> {
    // SAFETY: COM calls on owned interfaces; off the speller thread they fail with CO_E_NOTINITIALIZED, not UB.
    unsafe {
        let factory: ISpellCheckerFactory =
            CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let supported = read(&factory.SupportedLanguages().ok()?);
        let tongue = tongue_chosen(&supported, asked, own_locale().as_deref())?;
        factory.CreateSpellChecker(&HSTRING::from(tongue)).ok()
    }
}

fn primary(tag: &str) -> &str {
    tag.split(['-', '_']).next().unwrap_or(tag)
}

fn tongue_chosen(supported: &[String], asked: Option<&str>, own: Option<&str>) -> Option<String> {
    let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    let kin = |a: &str, b: &str| same(primary(a), primary(b));
    let exact = |tag: &str| supported.iter().find(|one| same(one, tag)).cloned();
    let family = |tag: &str| supported.iter().find(|one| kin(one, tag)).cloned();
    let own = own.filter(|tag| !tag.is_empty());
    // Words read in a language they are not in would all be wrong, so no kin of theirs means no speller.
    let asked = asked.filter(|tag| !tag.is_empty()).or(own)?;
    exact(asked)
        .or_else(|| own.filter(|o| kin(asked, o)).and_then(exact))
        .or_else(|| family(asked))
}

#[cfg(test)]
#[path = "spelling_test.rs"]
mod tests;
