// WebKit hands the window's message handlers to every frame, and asks one delegate about every frame's navigation. wry
// says neither which frame speaks nor which one is leaving, so both questions are put here first, where WebKit answers
// them: in the app's own process, out of a page's reach, and without counting on the invoke key staying secret.

use std::cell::RefCell;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Imp, Method, Sel};
use objc2::{ClassType, MainThreadMarker, msg_send, sel};
use objc2_foundation::{NSError, NSString};
use objc2_web_kit::{
    WKContentRuleList, WKContentRuleListStore, WKFrameInfo, WKNavigationAction,
    WKNavigationActionPolicy, WKScriptMessage, WKUserContentController, WKWebView,
};
use tisty_core::witness::{self, channel};

use crate::plugin_frame::SCHEME;

type Any = NonNull<AnyObject>;
type Decide = DynBlock<dyn Fn(WKNavigationActionPolicy)>;
type Answer = RcBlock<dyn Fn(WKNavigationActionPolicy)>;

// WebView2 is started with no name it can resolve. WebKit takes no such argument, and its hints to look a name up or to
// connect ahead ask no content policy, but they do ask these rules: no frame inside a window reaches an address.
const NO_ADDRESS: &str = r#"[
  {"trigger": {"url-filter": "^https?:", "load-context": ["child-frame"]}, "action": {"type": "block"}},
  {"trigger": {"url-filter": "^wss?:", "load-context": ["child-frame"]}, "action": {"type": "block"}}
]"#;

// Whether some handler went through here: were wry to hand its own to WebKit another way, no plugin's frame would load.
static HEARD_APART: AtomicBool = AtomicBool::new(false);

/// Puts both questions in place, once. A window made before them keeps its own rule, which lets no plugin frame load, so
/// this is asked before the first one; `false` where WebKit has not, or no longer has, what they stand on, and then no
/// plugin loads.
pub fn installed() -> bool {
    static INSTALLED: OnceLock<bool> = OnceLock::new();
    // The handlers first: only the second lets a plugin's frame in, and never with the first one missing.
    *INSTALLED.get_or_init(|| handlers_watched() && delegates_watched())
}

/// Whether a frame's hints to connect ahead are held to the rules too; `false` where WebKit does not say what it is.
pub fn hints_held() -> bool {
    static HELD: OnceLock<bool> = OnceLock::new();
    *HELD.get_or_init(|| tauri::webview_version().is_ok_and(|one| hints_ask_the_rules(&one)))
}

// Before 621.2.5, which came with macOS 15.5, the hints asked the rules nothing either, so a frame could still connect
// out, and only Tisty's own plugins open there. The first part leads with the system's own number: 20621 is 621 on macOS 15, and 22625 is 625 on macOS 27.
pub(super) fn hints_ask_the_rules(webkit: &str) -> bool {
    let mut parts = webkit.split('.').map(str::parse::<u32>);
    let mut next = || parts.next().and_then(Result::ok);
    let Some(line) = next() else {
        return false;
    };
    (line % 1000, next().unwrap_or(0), next().unwrap_or(0)) >= (621, 2, 5)
}

#[allow(unsafe_code)]
fn handlers_watched() -> bool {
    let asked = sel!(addScriptMessageHandler:name:);
    replaced(WKUserContentController::class(), asked, |was| {
        // SAFETY: the method takes these two objects and returns nothing.
        let add: unsafe extern "C-unwind" fn(Any, Sel, *mut AnyObject, *mut AnyObject) =
            unsafe { std::mem::transmute(was) };
        RcBlock::new(
            move |controller: Any, handler: *mut AnyObject, name: *mut AnyObject| {
                // SAFETY: WebKit's caller passes a live handler or nil.
                let kept = unsafe { handler.as_ref() }.is_none_or(|one| heard_apart(one.class()));
                // A handler that cannot be held to the window is left out: the window has its other road, `ipc://`.
                if kept {
                    unsafe { add(controller, asked, handler, name) };
                }
            },
        )
    })
}

#[allow(unsafe_code)]
fn delegates_watched() -> bool {
    let asked = sel!(setNavigationDelegate:);
    replaced(WKWebView::class(), asked, |was| {
        // SAFETY: the method takes one object and returns nothing.
        let set: unsafe extern "C-unwind" fn(Any, Sel, *mut AnyObject) =
            unsafe { std::mem::transmute(was) };
        RcBlock::new(move |view: Any, delegate: *mut AnyObject| {
            // SAFETY: WebKit's caller passes a live delegate or nil.
            if let Some(one) = unsafe { delegate.as_ref() } {
                // One that decides nothing keeps WebKit's own rule.
                decided_apart(one.class(), let_in_without_network);
            }
            unsafe { set(view, asked, delegate) };
        })
    })
}

/// Has every handler of this class hear the window alone, never a frame inside it.
#[allow(unsafe_code)]
pub(super) fn heard_apart(handlers: &'static AnyClass) -> bool {
    let asked = sel!(userContentController:didReceiveScriptMessage:);
    let held = replaced(handlers, asked, |was| {
        // SAFETY: the method takes these two objects and returns nothing.
        let hear: unsafe extern "C-unwind" fn(Any, Sel, Any, NonNull<WKScriptMessage>) =
            unsafe { std::mem::transmute(was) };
        RcBlock::new(
            move |handler: Any, controller: Any, message: NonNull<WKScriptMessage>| {
                // SAFETY: WebKit calls this on the main thread with a live message.
                if unsafe { the_window_speaks(&message.as_ref().frameInfo()) } {
                    unsafe { hear(handler, asked, controller, message) };
                }
            },
        )
    });
    if held {
        HEARD_APART.store(true, Ordering::Release);
    }
    held
}

/// Has every delegate of this class asked about everything but what is answered here: a plugin's page inside a frame, by
/// `let_in`, and a page some frame other than Tisty's writes itself, which never loads.
#[allow(unsafe_code)]
pub(super) fn decided_apart(delegates: &'static AnyClass, let_in: fn(Any, Answer)) -> bool {
    let asked = sel!(webView:decidePolicyForNavigationAction:decisionHandler:);
    replaced(delegates, asked, |was| {
        // SAFETY: the method takes these objects and a block, and returns nothing.
        let decide: unsafe extern "C-unwind" fn(
            Any,
            Sel,
            Any,
            NonNull<WKNavigationAction>,
            NonNull<Decide>,
        ) = unsafe { std::mem::transmute(was) };
        RcBlock::new(
            move |delegate: Any,
                  view: Any,
                  action: NonNull<WKNavigationAction>,
                  answer: NonNull<Decide>| {
                // SAFETY: WebKit calls this on the main thread with a live action and a block it awaits once.
                unsafe {
                    match a_plugin_frame_loads(action.as_ref()) {
                        Some(true) => let_in(view, answer.as_ref().copy()),
                        Some(false) => answer.as_ref().call((WKNavigationActionPolicy::Cancel,)),
                        None => decide(delegate, asked, view, action, answer),
                    }
                }
            },
        )
    })
}

// A frame inside the window is not the window, and neither is a page with no origin of its own or one a plugin serves.
#[allow(unsafe_code)]
unsafe fn the_window_speaks(frame: &WKFrameInfo) -> bool {
    unsafe { frame.isMainFrame() && an_app_origin(&frame.securityOrigin().protocol().to_string()) }
}

pub(super) fn an_app_origin(protocol: &str) -> bool {
    !protocol.is_empty() && !protocol.eq_ignore_ascii_case(SCHEME)
}

// `None` leaves it to the window's rule, which lets the window go to no plugin's page.
#[allow(unsafe_code)]
unsafe fn a_plugin_frame_loads(action: &WKNavigationAction) -> Option<bool> {
    if !HEARD_APART.load(Ordering::Acquire) {
        return None;
    }
    unsafe {
        let url = action.request().URL()?;
        let scheme = url.scheme()?.to_string();
        if written_by_a_page(&scheme, &url.absoluteString()?.to_string()) {
            return (!asked_by_the_app(action)).then_some(false);
        }
        if !scheme.eq_ignore_ascii_case(SCHEME) || action.targetFrame()?.isMainFrame() {
            return None;
        }
        Some(!action.shouldPerformDownload())
    }
}

// The window's rule lets these in for Tisty's own frames, and is not told which frame asks.
fn written_by_a_page(scheme: &str, url: &str) -> bool {
    scheme.eq_ignore_ascii_case("blob") || url.to_ascii_lowercase().starts_with("about:srcdoc")
}

// WebKit may leave out who asked, whatever its header says, and then nobody did.
#[allow(unsafe_code)]
unsafe fn asked_by_the_app(action: &WKNavigationAction) -> bool {
    let asking: Option<Retained<WKFrameInfo>> = unsafe { msg_send![action, sourceFrame] };
    asking.is_some_and(|frame| {
        an_app_origin(&unsafe { frame.securityOrigin().protocol() }.to_string())
    })
}

thread_local! {
    static RULES: RefCell<Option<Retained<WKContentRuleList>>> = const { RefCell::new(None) };
}

// The frame waits for its window to hold the rules, and does not load if they cannot be made.
#[allow(unsafe_code)]
fn let_in_without_network(view: Any, answer: Answer) {
    // SAFETY: WebKit asks on the main thread about a live view, and its controller is the one the view was made with.
    let controller = unsafe {
        view.cast::<WKWebView>()
            .as_ref()
            .configuration()
            .userContentController()
    };
    if let Some(rules) = RULES.with_borrow(Clone::clone) {
        unsafe { controller.addContentRuleList(&rules) };
        return answer.call((WKNavigationActionPolicy::Allow,));
    }
    let store = MainThreadMarker::new()
        .and_then(|main| unsafe { WKContentRuleListStore::defaultStore(main) });
    let Some(store) = store else {
        return kept_out(&answer);
    };
    let made = RcBlock::new(move |rules: *mut WKContentRuleList, _: *mut NSError| {
        // SAFETY: WebKit answers once, on the main thread, with the rules or nil.
        let Some(rules) = (unsafe { Retained::retain(rules) }) else {
            return kept_out(&answer);
        };
        unsafe { controller.addContentRuleList(&rules) };
        RULES.set(Some(rules));
        answer.call((WKNavigationActionPolicy::Allow,));
    });
    unsafe {
        store.compileContentRuleListForIdentifier_encodedContentRuleList_completionHandler(
            Some(&NSString::from_str("plugin-frames")),
            Some(&NSString::from_str(NO_ADDRESS)),
            Some(&made),
        );
    }
}

// A frame that never loads looks the same as an empty one, so the log is where it can be told.
fn kept_out(answer: &Answer) {
    witness::warn(
        channel::WINDOW,
        "a plugin's frame did not load: the rules that keep it off the network could not be made",
        &[],
    );
    answer.call((WKNavigationActionPolicy::Cancel,));
}

// Replaces a method once, with a block made from what it did before; `false` where the class has no such method.
#[allow(unsafe_code)]
fn replaced<F: ?Sized + 'static>(
    class: &'static AnyClass,
    asked: Sel,
    with: impl FnOnce(Imp) -> RcBlock<F>,
) -> bool {
    static DONE: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    let Some(method) = class.instance_method(asked) else {
        return false;
    };
    let mut done = DONE.lock().unwrap_or_else(PoisonError::into_inner);
    let one = std::ptr::from_ref::<Method>(method) as usize;
    if !done.contains(&one) {
        let block = with(method.implementation());
        // SAFETY: the runtime copies the block for good, and each caller's block takes what the method takes after its
        // selector, which is what `imp_implementationWithBlock` passes on.
        unsafe {
            let ours = objc2::ffi::imp_implementationWithBlock(RcBlock::as_ptr(&block).cast());
            method.set_implementation(ours);
        }
        done.push(one);
    }
    true
}

#[cfg(test)]
#[path = "frame_guard_test.rs"]
mod tests;
