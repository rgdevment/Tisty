use std::sync::Mutex;
use std::time::{Duration, Instant};

use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};
use tauri::{AppHandle, Manager, Runtime};

use super::plugin_window::open_one;
use crate::plugin_bridge::Approved;
use crate::to_window::ToWindow;
use crate::viewing::{self, Shown, Views};
use crate::{Session, native};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaving {
    Window,
    Tisty,
}

impl Leaving {
    const fn words(self, silent: bool) -> (&'static str, &'static str) {
        match (self, silent) {
            (Self::Window, false) => ("pluginUnsavedClose", "pluginUnsavedCloseYes"),
            (Self::Window, true) => ("pluginSilentClose", "pluginUnsavedCloseYes"),
            (Self::Tisty, false) => ("pluginUnsavedQuit", "pluginUnsavedQuitYes"),
            (Self::Tisty, true) => ("pluginSilentQuit", "pluginUnsavedQuitYes"),
        }
    }
}

/// What a page's frame has not said yet when its window leaves. A window with no page to answer is not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LastWords {
    Unasked,
    Awaited { round: u64, leaving: Leaving },
    Told(Instant),
}

const ANSWERS_WITHIN: Duration = Duration::from_secs(2);

fn drawn_by(views: &Views, label: &str) -> Option<String> {
    match viewing::shown_in(views, label) {
        Ok(Shown::Block(fenced)) => Some(fenced.plugin),
        _ => None,
    }
}

pub(crate) fn let_go(views: &Views, label: &str) {
    if let Ok(mut shown) = views.shown.lock() {
        shown.remove(label);
    }
    viewing::mark_unsaved(views, label, false);
}

pub(crate) fn forgotten(views: &Views, label: &str) {
    asked(views, label);
    if let Ok(mut held) = views.last_words.lock() {
        held.remove(label);
    }
}

pub(crate) fn answers(views: &Views, label: &str) {
    if let Ok(mut held) = views.last_words.lock() {
        held.entry(label.to_owned()).or_insert(LastWords::Unasked);
    }
}

fn may_answer(views: &Views, label: &str) -> bool {
    views
        .last_words
        .lock()
        .is_ok_and(|held| held.contains_key(label))
}

fn is_asked(views: &Views, label: &str) -> bool {
    views
        .asking
        .lock()
        .is_ok_and(|held| held.contains_key(label))
}

fn told_just_now(views: &Views, label: &str) -> bool {
    views.last_words.lock().is_ok_and(|held| {
        matches!(held.get(label), Some(LastWords::Told(at)) if at.elapsed() < ANSWERS_WITHIN)
    })
}

/// The round to wait for, or none while one is already awaited.
fn awaits(views: &Views, label: &str, leaving: Leaving) -> Option<u64> {
    let mut held = views.last_words.lock().ok()?;
    if let Some(LastWords::Awaited { leaving: kept, .. }) = held.get_mut(label) {
        if leaving == Leaving::Tisty {
            *kept = leaving;
        }
        return None;
    }
    let round = views
        .made
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    held.insert(label.to_owned(), LastWords::Awaited { round, leaving });
    Some(round)
}

/// How the window was leaving, when that round is the one awaited.
fn ended(views: &Views, label: &str, round: u64) -> Option<Leaving> {
    let mut held = views.last_words.lock().ok()?;
    match held.get(label) {
        Some(LastWords::Awaited {
            round: kept,
            leaving,
        }) if *kept == round => {
            let leaving = *leaving;
            held.insert(label.to_owned(), LastWords::Told(Instant::now()));
            Some(leaving)
        }
        _ => None,
    }
}

/// What the person just wrote may still be on its way from the plugin's page, so its window hears it before it goes.
pub(crate) fn holds_back<R: Runtime>(app: &AppHandle<R>, label: &str, leaving: Leaving) -> bool {
    let views = app.state::<Views>();
    let Some(plugin) = drawn_by(&views, label) else {
        return false;
    };
    if viewing::is_unsaved(&views, label) || is_asked(&views, label) {
        return asks_first(app, label, plugin, leaving, false);
    }
    if !may_answer(&views, label) || told_just_now(&views, label) {
        return false;
    }
    let Some(window) = app.get_webview_window(label) else {
        let_go(&views, label);
        return false;
    };
    let Some(round) = awaits(&views, label, leaving) else {
        return true;
    };
    let _ = ToWindow::BlockLeaving(round).to(&window, label);
    let (app, label) = (app.clone(), label.to_owned());
    std::thread::spawn(move || {
        std::thread::sleep(ANSWERS_WITHIN);
        heard(&app, &label, round, false);
    });
    true
}

/// Quitting waits while a window holds what is not saved, and that window asks first.
pub(crate) fn any_holds_back<R: Runtime>(app: &AppHandle<R>) -> bool {
    let labels: Vec<String> = match app.state::<Views>().shown.lock() {
        Ok(shown) => shown.keys().cloned().collect(),
        Err(_) => return false,
    };
    labels
        .iter()
        .any(|label| holds_back(app, label, Leaving::Tisty))
}

/// The page said all it had, or never answered: then nobody knows, and the person is asked.
pub(crate) fn heard<R: Runtime>(app: &AppHandle<R>, label: &str, round: u64, answered: bool) {
    let views = app.state::<Views>();
    let Some(leaving) = ended(&views, label, round) else {
        return;
    };
    let Some(plugin) = drawn_by(&views, label) else {
        return;
    };
    let unsaved = viewing::is_unsaved(&views, label);
    if (unsaved || !answered) && asks_first(app, label, plugin, leaving, !unsaved) {
        return;
    }
    match leaving {
        Leaving::Window => closed(app, label),
        Leaving::Tisty => crate::desktop::parting(app),
    }
}

fn closed<R: Runtime>(app: &AppHandle<R>, label: &str) {
    let_go(&app.state::<Views>(), label);
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.destroy();
    }
}

fn asking(views: &Views, label: &str, leaving: Leaving) -> bool {
    views.asking.lock().is_ok_and(|mut held| {
        let Some(kept) = held.get_mut(label) else {
            held.insert(label.to_owned(), leaving);
            return true;
        };
        if leaving == Leaving::Tisty {
            *kept = leaving;
        }
        false
    })
}

pub(crate) fn asked(views: &Views, label: &str) -> Option<Leaving> {
    views.asking.lock().ok()?.remove(label)
}

fn asks_first<R: Runtime>(
    app: &AppHandle<R>,
    label: &str,
    plugin: String,
    leaving: Leaving,
    silent: bool,
) -> bool {
    let views = app.state::<Views>();
    let Some(window) = app.get_webview_window(label) else {
        let_go(&views, label);
        return false;
    };
    viewing::brought(&window);
    if !asking(&views, label, leaving) {
        return true;
    }
    let lang = viewing::lang_of(app);
    let named = open_one(&app.state::<Mutex<Session>>(), &plugin)
        .ok()
        .map(|open| open.named_in(lang).to_owned())
        .or_else(|| Some(app.state::<Approved>().record(&plugin)?.name))
        .unwrap_or(plugin);
    let (question, yes) = leaving.words(silent);
    let leave = native::text(lang, yes);
    let dialog = AsyncMessageDialog::new()
        .set_title("Tisty")
        .set_description(native::with(lang, question, &[("name", &named)]))
        .set_level(MessageLevel::Warning)
        .set_buttons(choices(native::text(lang, "pluginUnsavedStay"), leave))
        .set_parent(&window);
    let (here, label) = (app.clone(), label.to_owned());
    let _ = app.run_on_main_thread(move || {
        let chosen = dialog.show();
        std::thread::spawn(move || {
            let chosen = tauri::async_runtime::block_on(chosen);
            answered(&here, &label, leaves(&chosen, leave));
        });
    });
    true
}

// Enter presses the first one on every system.
fn choices(stay: &str, leave: &str) -> MessageButtons {
    MessageButtons::OkCancelCustom(stay.to_owned(), leave.to_owned())
}

// Escape, or closing the question, comes back as `Cancel`: only the button pressed says its words.
fn leaves(chosen: &MessageDialogResult, leave: &str) -> bool {
    matches!(chosen, MessageDialogResult::Custom(words) if words == leave)
}

fn answered<R: Runtime>(app: &AppHandle<R>, label: &str, leaves: bool) {
    let views = app.state::<Views>();
    let leaving = asked(&views, label);
    if !leaves {
        return;
    }
    closed(app, label);
    if leaving == Some(Leaving::Tisty) {
        crate::desktop::parting(app);
    }
}

#[cfg(test)]
#[path = "plugin_unsaved_test.rs"]
mod tests;
