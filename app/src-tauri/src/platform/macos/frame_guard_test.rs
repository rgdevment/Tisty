use std::cell::{Cell, RefCell};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{AllocAnyThread, ClassType, DefinedClass, define_class, msg_send};
use objc2_foundation::{NSString, NSURL, NSURLRequest};
use objc2_web_kit::WKNavigationActionPolicy;

use super::*;

// What WebKit hands over cannot be made by hand, so these answer the same questions.
define_class!(
    #[unsafe(super(NSObject))]
    #[name = "TistyTestOrigin"]
    #[ivars = String]
    struct Origin;

    impl Origin {
        #[unsafe(method_id(protocol))]
        fn protocol(&self) -> Retained<NSString> {
            NSString::from_str(self.ivars())
        }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "TistyTestFrame"]
    #[ivars = (bool, Retained<Origin>)]
    struct Frame;

    impl Frame {
        #[unsafe(method(isMainFrame))]
        fn is_main(&self) -> bool {
            self.ivars().0
        }

        #[unsafe(method_id(securityOrigin))]
        fn origin(&self) -> Retained<Origin> {
            self.ivars().1.clone()
        }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "TistyTestMessage"]
    #[ivars = Retained<Frame>]
    struct Message;

    impl Message {
        #[unsafe(method_id(frameInfo))]
        fn frame(&self) -> Retained<Frame> {
            self.ivars().clone()
        }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "TistyTestAction"]
    #[ivars = (String, Option<Retained<Frame>>, bool, Option<Retained<Frame>>)]
    struct Action;

    impl Action {
        #[unsafe(method_id(request))]
        fn request(&self) -> Retained<NSURLRequest> {
            let url = NSURL::URLWithString(&NSString::from_str(&self.ivars().0)).unwrap();
            NSURLRequest::requestWithURL(&url)
        }

        #[unsafe(method_id(targetFrame))]
        fn target(&self) -> Option<Retained<Frame>> {
            self.ivars().1.clone()
        }

        #[unsafe(method_id(sourceFrame))]
        fn source(&self) -> Option<Retained<Frame>> {
            self.ivars().3.clone()
        }

        #[unsafe(method(shouldPerformDownload))]
        fn downloads(&self) -> bool {
            self.ivars().2
        }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "TistyTestHandler"]
    #[ivars = Cell<u32>]
    struct Handler;

    impl Handler {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn heard(&self, _controller: &NSObject, _message: &NSObject) {
            self.ivars().set(self.ivars().get() + 1);
        }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "TistyTestDelegate"]
    #[ivars = Cell<u32>]
    struct Delegate;

    impl Delegate {
        // The window's rule stands for any answer: these tests only ask whether it was the one to give it.
        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        fn decided(&self, _view: &NSObject, _action: &NSObject, answer: &Decide) {
            self.ivars().set(self.ivars().get() + 1);
            answer.call((WKNavigationActionPolicy::Cancel,));
        }
    }
);

#[allow(unsafe_code)]
fn made<T: DefinedClass + ClassType<Super = NSObject> + AllocAnyThread>(
    holding: T::Ivars,
) -> Retained<T> {
    let this = T::alloc().set_ivars(holding);
    unsafe { msg_send![super(this), init] }
}

fn frame(main: bool, protocol: &str) -> Retained<Frame> {
    made::<Frame>((main, made::<Origin>(protocol.to_string())))
}

#[allow(unsafe_code)]
fn times_heard(frames: &[(bool, &str)]) -> u32 {
    let handler = made::<Handler>(Cell::new(0));
    assert!(heard_apart(Handler::class()));
    let controller = NSObject::new();
    for (main, protocol) in frames {
        let message = made::<Message>(frame(*main, protocol));
        let _: () = unsafe {
            msg_send![&*handler, userContentController: &*controller, didReceiveScriptMessage: &*message]
        };
    }
    handler.ivars().get()
}

#[test]
fn only_the_window_is_heard_never_a_frame_inside_it() {
    assert_eq!(times_heard(&[(true, "tauri")]), 1);
    assert_eq!(times_heard(&[(true, "http"), (true, "file")]), 2);
    for inside in ["tauri", "tisty-plugin", "http", ""] {
        assert_eq!(times_heard(&[(false, inside)]), 0, "{inside}");
    }
}

#[test]
fn a_page_in_the_windows_place_with_no_origin_or_a_plugins_is_not_heard() {
    for at_the_top in ["", "tisty-plugin", "Tisty-Plugin"] {
        assert_eq!(times_heard(&[(true, at_the_top)]), 0, "{at_the_top}");
    }
}

#[test]
fn a_class_watched_twice_still_hears_each_message_once() {
    assert!(heard_apart(Handler::class()) && heard_apart(Handler::class()));
    assert_eq!(times_heard(&[(true, "tauri")]), 1);
}

#[test]
fn a_class_without_the_method_is_said_not_to_be_held() {
    assert!(!heard_apart(NSObject::class()));
    assert!(!decided_apart(NSObject::class(), let_in));
}

fn let_in(_view: Any, answer: Answer) {
    answer.call((WKNavigationActionPolicy::Allow,));
}

fn asked(url: &str, target: Option<bool>, downloads: bool) -> (u32, Vec<WKNavigationActionPolicy>) {
    asked_from(url, target, downloads, Some("tauri"))
}

// Who answered, and what: the window's rule counts the times it was asked.
#[allow(unsafe_code)]
fn asked_from(
    url: &str,
    target: Option<bool>,
    downloads: bool,
    from: Option<&str>,
) -> (u32, Vec<WKNavigationActionPolicy>) {
    assert!(heard_apart(Handler::class()) && decided_apart(Delegate::class(), let_in));
    let delegate = made::<Delegate>(Cell::new(0));
    let target = target.map(|main| frame(main, "tauri"));
    let source = from.map(|protocol| frame(false, protocol));
    let action = made::<Action>((url.to_string(), target, downloads, source));
    let view = NSObject::new();
    let answers = std::rc::Rc::new(RefCell::new(Vec::new()));
    let noting = answers.clone();
    let answer = RcBlock::new(move |policy: WKNavigationActionPolicy| {
        noting.borrow_mut().push(policy);
    });
    let answer: &Decide = &answer;
    let _: () = unsafe {
        msg_send![&*delegate, webView: &*view, decidePolicyForNavigationAction: &*action, decisionHandler: answer]
    };
    let answered = answers.borrow().clone();
    (delegate.ivars().get(), answered)
}

const PLUGIN: &str = "tisty-plugin://localhost/demo/index.html";

#[test]
fn a_plugins_page_loads_in_a_frame_without_asking_the_windows_rule() {
    for url in [PLUGIN, "TISTY-PLUGIN://localhost/demo/index.html"] {
        assert_eq!(
            asked(url, Some(false), false),
            (0, vec![WKNavigationActionPolicy::Allow]),
            "{url}"
        );
    }
}

#[test]
fn the_window_and_a_new_one_ask_the_windows_rule_about_a_plugins_page() {
    for target in [Some(true), None] {
        assert_eq!(
            asked(PLUGIN, target, false),
            (1, vec![WKNavigationActionPolicy::Cancel]),
            "{target:?}"
        );
    }
}

#[test]
fn a_frame_that_goes_anywhere_else_asks_the_windows_rule() {
    for url in [
        "https://example.com/",
        "tauri://localhost/index.html",
        "about:srcdoc",
        "blob:tauri://localhost/1",
        "data:text/html,hi",
    ] {
        assert_eq!(asked(url, Some(false), false).0, 1, "{url}");
    }
}

const WRITTEN: [&str; 4] = [
    "about:srcdoc",
    "ABOUT:srcdoc",
    "blob:tauri://localhost/1",
    "blob:null/1",
];

#[test]
fn a_page_tisty_writes_in_a_frame_is_left_to_the_windows_rule() {
    for url in WRITTEN {
        for from in ["tauri", "http", "file"] {
            assert_eq!(
                asked_from(url, Some(false), false, Some(from)).0,
                1,
                "{url} from {from}"
            );
        }
    }
}

#[test]
fn a_page_a_plugin_writes_never_loads_nor_reaches_the_windows_rule() {
    for url in WRITTEN {
        for from in [Some(""), Some("tisty-plugin"), Some("Tisty-Plugin"), None] {
            for target in [Some(false), Some(true), None] {
                assert_eq!(
                    asked_from(url, target, false, from),
                    (0, vec![WKNavigationActionPolicy::Cancel]),
                    "{url} from {from:?} into {target:?}"
                );
            }
        }
    }
}

#[test]
fn a_plugin_frame_downloads_nothing() {
    assert_eq!(
        asked(PLUGIN, Some(false), true),
        (0, vec![WKNavigationActionPolicy::Cancel])
    );
}

#[test]
fn the_hints_ask_the_rules_from_macos_15_5() {
    for (webkit, asks) in [
        ("18615.1.26.110.1", false),
        ("19618.3.11.13.3", false),
        ("20621.1.15.11.10", false),
        ("20621.2.4", false),
        ("20621", false),
        ("20621.2.5.11.8", true),
        ("20622.1", true),
        ("21622.1.22.11.15", true),
        ("22625.1.29.11.28", true),
        ("", false),
        ("unknown", false),
        ("-1.2.5", false),
    ] {
        assert_eq!(hints_ask_the_rules(webkit), asks, "{webkit}");
    }
}

#[test]
fn the_guard_goes_in_place_whatever_the_hints_ask() {
    let webkit = tauri::webview_version().unwrap();
    for _ in 0..2 {
        assert!(installed(), "{webkit}");
        assert_eq!(hints_held(), hints_ask_the_rules(&webkit), "{webkit}");
    }
}
