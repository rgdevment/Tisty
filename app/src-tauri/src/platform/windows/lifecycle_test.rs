use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::SeqCst};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{RDW_INTERNALPAINT, RedrawWindow};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DispatchMessageW, ENDSESSION_CLOSEAPP, GetMessageW, MSG, PostMessageW,
    SMTO_NORMAL, SendMessageTimeoutW, WM_APP, WM_PAINT, WM_QUERYENDSESSION, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_POPUP, WS_VISIBLE,
};
use windows::core::w;

use super::{Warning, listens};

const ANSWER: u32 = WM_APP + 1;
const BLOCK: u32 = WM_APP + 2;
const PLENTY: Duration = Duration::from_secs(20);

#[derive(Default)]
struct Seen {
    answered: Arc<AtomicU64>,
    told: AtomicUsize,
    painted: AtomicUsize,
    painted_by_the_answer: AtomicUsize,
    given_up: AtomicUsize,
}

#[allow(unsafe_code)]
unsafe extern "system" fn watching(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    seen: usize,
) -> LRESULT {
    let seen = unsafe { &*(seen as *const Seen) };
    match message {
        ANSWER => {
            let painted = seen.painted.load(SeqCst);
            seen.painted_by_the_answer.store(painted, SeqCst);
            seen.answered.fetch_max(wparam.0 as u64, SeqCst);
        }
        BLOCK => std::thread::sleep(Duration::from_millis(wparam.0 as u64)),
        WM_PAINT => {
            seen.painted.fetch_add(1, SeqCst);
        }
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

// A window on a thread of its own, as the event loop's is, so the asking can block on it.
#[allow(unsafe_code)]
fn a_window(
    seen: &Arc<Seen>,
    patience: Duration,
    tell: impl Fn(isize, u64) + Send + 'static,
) -> isize {
    let (hand, got) = std::sync::mpsc::channel();
    let seen = Arc::clone(seen);
    std::thread::spawn(move || unsafe {
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("STATIC"),
            w!(""),
            WS_POPUP | WS_VISIBLE,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        )
        .expect("a window");
        let watched = Arc::as_ptr(&seen) as usize;
        assert!(SetWindowSubclass(hwnd, Some(watching), 2, watched).as_bool());
        let at = hwnd.0 as isize;
        let counted = Arc::clone(&seen);
        let warning = Warning::new(
            Box::new(move |round| tell(at, round)),
            Arc::clone(&seen.answered),
            patience,
            Arc::new(move || {
                counted.given_up.fetch_add(1, SeqCst);
            }),
        );
        assert!(listens(hwnd, warning));
        hand.send(at).expect("the test is waiting");
        let mut message = MSG::default();
        while GetMessageW(&raw mut message, None, 0, 0).as_bool() {
            DispatchMessageW(&raw const message);
        }
    });
    got.recv().expect("the window")
}

#[allow(unsafe_code)]
fn asked(at: isize) -> (usize, Duration) {
    let began = Instant::now();
    let mut said = 0;
    let sent = unsafe {
        SendMessageTimeoutW(
            HWND(at as _),
            WM_QUERYENDSESSION,
            WPARAM(0),
            LPARAM(ENDSESSION_CLOSEAPP as isize),
            SMTO_NORMAL,
            30_000,
            Some(&raw mut said),
        )
    };
    assert_ne!(sent.0, 0, "the window answered Windows");
    (said, began.elapsed())
}

#[allow(unsafe_code)]
fn post(at: isize, message: u32, what: u64) {
    unsafe {
        PostMessageW(
            Some(HWND(at as _)),
            message,
            WPARAM(what as usize),
            LPARAM(0),
        )
    }
    .expect("posted");
}

fn answer(at: isize, round: u64) {
    post(at, ANSWER, round);
}

#[test]
fn the_answer_reaches_the_window_through_the_wait_itself() {
    let seen = Arc::new(Seen::default());
    let at = a_window(&seen, PLENTY, answer);

    let (said, took) = asked(at);

    assert_eq!(seen.answered.load(SeqCst), 1);
    assert!(took < PLENTY, "{took:?}");
    assert_ne!(said, 0, "Windows may go ahead");
}

#[test]
fn a_window_that_never_answers_does_not_hold_windows_back() {
    let seen = Arc::new(Seen::default());
    let patience = Duration::from_millis(150);
    let at = a_window(&seen, patience, |_, _| {});

    let (said, took) = asked(at);

    assert!(took >= patience, "{took:?}");
    assert!(took < PLENTY, "{took:?}");
    assert_ne!(said, 0, "Windows may go ahead");
    std::thread::sleep(patience * 3);
    assert_eq!(seen.given_up.load(SeqCst), 0, "the wait ended by itself");
}

#[test]
fn a_shutdown_called_off_is_asked_about_again_the_next_time() {
    let seen = Arc::new(Seen::default());
    let counted = Arc::clone(&seen);
    let at = a_window(&seen, PLENTY, move |at, round| {
        counted.told.fetch_add(1, SeqCst);
        answer(at, round);
    });

    asked(at);
    asked(at);

    assert_eq!(seen.told.load(SeqCst), 2);
    assert_eq!(seen.answered.load(SeqCst), 2);
}

#[test]
fn a_late_answer_does_not_speak_for_a_newer_question() {
    let seen = Arc::new(Seen::default());
    let patience = Duration::from_millis(150);
    let at = a_window(&seen, patience, |at, round| {
        if round == 2 {
            answer(at, 1);
        }
    });

    asked(at);
    let (_, took) = asked(at);

    assert!(took >= patience, "the old answer closed it: {took:?}");
}

#[test]
fn a_warning_that_fell_over_is_still_heard_the_next_time() {
    let seen = Arc::new(Seen::default());
    let counted = Arc::clone(&seen);
    let at = a_window(&seen, PLENTY, move |at, round| {
        counted.told.fetch_add(1, SeqCst);
        assert_ne!(round, 1, "falls over on purpose");
        answer(at, round);
    });

    let (said, _) = asked(at);
    assert_ne!(said, 0, "Windows may go ahead");
    asked(at);

    assert_eq!(seen.told.load(SeqCst), 2);
}

#[test]
fn a_message_that_blocks_the_wait_cannot_hold_windows_for_good() {
    let seen = Arc::new(Seen::default());
    let at = a_window(&seen, Duration::from_millis(50), |at, _| {
        post(at, BLOCK, 600);
    });

    asked(at);

    assert_eq!(seen.given_up.load(SeqCst), 1);
}

#[test]
#[allow(unsafe_code)]
fn paint_waits_until_the_event_loop_has_the_thread_back() {
    let seen = Arc::new(Seen::default());
    let at = a_window(&seen, PLENTY, |at, round| {
        unsafe {
            let _ = RedrawWindow(Some(HWND(at as _)), None, None, RDW_INTERNALPAINT);
        }
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            answer(at, round);
        });
    });

    asked(at);

    assert_eq!(seen.painted_by_the_answer.load(SeqCst), 0);
    let until = Instant::now() + PLENTY;
    while seen.painted.load(SeqCst) == 0 {
        assert!(Instant::now() < until, "the paint never came");
        std::thread::sleep(Duration::from_millis(5));
    }
}
