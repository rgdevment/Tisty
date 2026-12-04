use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send, sel};
use objc2_foundation::{NSArray, NSRange, NSString};
use tauri::{AppHandle, WebviewWindow};
use tisty_core::witness::{self, Fact, channel};

use crate::platform::{Current, Spelling};
use crate::spelling::Spelled;

impl Spelling for Current {
    fn run_there(&self, app: &AppHandle, job: impl FnOnce() + Send + 'static) -> Option<()> {
        app.run_on_main_thread(job).ok()
    }

    #[allow(unsafe_code)]
    fn spelled(&self, word: &str, _asked: Option<&str>) -> Spelled {
        let Some(checker) = checker() else {
            return Spelled::default();
        };
        let said = NSString::from_str(word);
        // SAFETY: public NSSpellChecker selectors with the types AppKit declares; the string outlives both calls.
        unsafe {
            let missed: NSRange =
                msg_send![&checker, checkSpellingOfString: &*said, startingAt: 0isize];
            if missed.length == 0 {
                return Spelled::default();
            }
            let none: Option<&NSString> = None;
            let guessed: Option<Retained<NSArray<NSString>>> = msg_send![
                &checker,
                guessesForWordRange: missed,
                inString: &*said,
                language: none,
                inSpellDocumentWithTag: 0isize
            ];
            let guesses = guessed
                .map(|all| all.iter().map(|one| one.to_string()).collect())
                .unwrap_or_default();
            Spelled {
                wrong: true,
                guesses,
            }
        }
    }

    #[allow(unsafe_code)]
    fn learned(&self, word: &str, _asked: Option<&str>) -> bool {
        let Some(checker) = checker() else {
            return false;
        };
        let said = NSString::from_str(word);
        // SAFETY: learnWord: is public AppKit API taking an NSString that outlives the call.
        unsafe {
            let _: () = msg_send![&checker, learnWord: &*said];
        }
        true
    }

    #[allow(unsafe_code)]
    fn proofread(&self, window: &WebviewWindow) {
        let done = window.with_webview(|webview| {
            let wk = webview.inner().cast::<AnyObject>();
            if wk.is_null() {
                return;
            }
            // Private selectors: asked before told, since a missing one raises an ObjC exception Rust cannot catch.
            unsafe {
                let spelling: bool =
                    msg_send![wk, respondsToSelector: sel!(setContinuousSpellCheckingEnabled:)];
                if spelling {
                    let _: () = msg_send![wk, setContinuousSpellCheckingEnabled: true];
                }
                let grammar: bool =
                    msg_send![wk, respondsToSelector: sel!(setGrammarCheckingEnabled:)];
                if grammar {
                    let _: () = msg_send![wk, setGrammarCheckingEnabled: true];
                }
            }
        });
        if let Err(e) = done {
            witness::warn(
                channel::WINDOW,
                "spell checking stayed off",
                &[("why", Fact::Why(e.to_string()))],
            );
        }
    }
}

#[allow(unsafe_code)]
fn checker() -> Option<Retained<AnyObject>> {
    // SAFETY: a public class method returning the shared speller, retained; it runs on the main thread only.
    unsafe { msg_send![class!(NSSpellChecker), sharedSpellChecker] }
}
