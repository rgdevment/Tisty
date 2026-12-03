#[cfg(target_os = "macos")]
use tisty_core::witness::Fact;
#[cfg(any(windows, target_os = "macos"))]
use tisty_core::witness::{self, channel};

#[cfg(target_os = "macos")]
use crate::worded;

/// The window answers in milliseconds; this is only for the window that never does.
const WINDOW_ANSWERS_WITHIN: std::time::Duration = std::time::Duration::from_millis(1500);

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub(crate) fn proofread(window: &tauri::WebviewWindow) {
    let done = window.with_webview(|webview| {
        use objc2::runtime::AnyObject;
        use objc2::{msg_send, sel};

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
            let grammar: bool = msg_send![wk, respondsToSelector: sel!(setGrammarCheckingEnabled:)];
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

/// Whether this process runs translated by Rosetta. Only an Apple Silicon Mac carries the key, so
/// an Intel one answers with an error, which reads as no.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub(crate) fn translated() -> bool {
    unsafe extern "C" {
        fn sysctlbyname(
            name: *const std::ffi::c_char,
            oldp: *mut std::ffi::c_void,
            oldlenp: *mut usize,
            newp: *mut std::ffi::c_void,
            newlen: usize,
        ) -> std::ffi::c_int;
    }
    let mut yes: std::ffi::c_int = 0;
    let mut len = size_of::<std::ffi::c_int>();
    let rc = unsafe {
        sysctlbyname(
            c"sysctl.proc_translated".as_ptr(),
            (&raw mut yes).cast(),
            &raw mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    rc == 0 && yes == 1
}

#[cfg(windows)]
pub(crate) fn answers_for(scheme: &str) -> bool {
    use windows::Win32::UI::Shell::{ASSOCSTR_APPID, ASSOCSTR_EXECUTABLE};

    answered_by(
        associated(scheme, ASSOCSTR_EXECUTABLE).as_deref(),
        associated(scheme, ASSOCSTR_APPID).as_deref(),
    )
}

#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) fn associated(
    scheme: &str,
    asked: windows::Win32::UI::Shell::ASSOCSTR,
) -> Option<String> {
    use windows::Win32::UI::Shell::{
        ASSOCF_INIT_IGNOREUNKNOWN, ASSOCF_IS_PROTOCOL, AssocQueryStringW,
    };
    use windows::core::{HSTRING, PWSTR, w};

    let scheme = HSTRING::from(scheme);
    let flags = ASSOCF_IS_PROTOCOL | ASSOCF_INIT_IGNOREUNKNOWN;
    let mut needed = 0u32;
    unsafe { AssocQueryStringW(flags, asked, &scheme, w!("open"), None, &raw mut needed) }
        .ok()
        .ok()?;
    if needed <= 1 {
        return None;
    }
    let mut said = vec![0u16; needed as usize];
    unsafe {
        AssocQueryStringW(
            flags,
            asked,
            &scheme,
            w!("open"),
            Some(PWSTR(said.as_mut_ptr())),
            &raw mut needed,
        )
    }
    .ok()
    .ok()?;
    let end = said.iter().position(|one| *one == 0).unwrap_or(said.len());
    Some(String::from_utf16_lossy(&said[..end]))
}

#[cfg(windows)]
pub(crate) fn answered_by(executable: Option<&str>, packaged: Option<&str>) -> bool {
    let picker = executable.is_some_and(|one| {
        std::path::Path::new(one)
            .file_name()
            .and_then(|leaf| leaf.to_str())
            .is_some_and(|leaf| leaf.eq_ignore_ascii_case("OpenWith.exe"))
    });
    if picker {
        return false;
    }
    executable.is_some_and(|one| !one.is_empty()) || packaged.is_some_and(a_package)
}

#[cfg(windows)]
fn a_package(id: &str) -> bool {
    id.get(..4)
        .is_some_and(|head| head.eq_ignore_ascii_case("appx"))
        || id.contains('!')
}

/// A crash, a hang and a reboot are left out: only being closed to be replaced reopens it.
#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) fn reopened_with(line: &str) -> windows::core::Result<()> {
    use windows::Win32::System::Recovery::{
        RESTART_NO_CRASH, RESTART_NO_HANG, RESTART_NO_REBOOT, RegisterApplicationRestart,
    };

    // Windows keeps its own copy of the line, so it need not outlive the call.
    unsafe {
        RegisterApplicationRestart(
            &windows::core::HSTRING::from(line),
            RESTART_NO_CRASH | RESTART_NO_HANG | RESTART_NO_REBOOT,
        )
    }
}

#[cfg(all(test, windows))]
#[allow(unsafe_code)]
pub(crate) fn reopens_with() -> (String, u32) {
    use windows::Win32::System::Recovery::GetApplicationRestartSettings;
    use windows::Win32::System::Threading::GetCurrentProcess;

    let mut line = [0u16; 1024];
    let mut size = line.len() as u32;
    let mut flags = 0;
    unsafe {
        GetApplicationRestartSettings(
            GetCurrentProcess(),
            Some(windows::core::PWSTR(line.as_mut_ptr())),
            &raw mut size,
            Some(&raw mut flags),
        )
    }
    .expect("this process is registered");
    let said = String::from_utf16_lossy(&line[..size as usize]);
    (said.trim_end_matches('\0').to_string(), flags)
}

/// Blocks until anything under `key` is written or made; false once it can no longer be watched.
#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) fn changed(key: &winreg::RegKey) -> bool {
    use windows::Win32::System::Registry::{
        HKEY, REG_NOTIFY_CHANGE_LAST_SET, REG_NOTIFY_CHANGE_NAME, RegNotifyChangeKeyValue,
    };

    // The handle stays open while `key` is borrowed, and a synchronous wait takes no event.
    unsafe {
        RegNotifyChangeKeyValue(
            HKEY(key.raw_handle() as _),
            true,
            REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET,
            None,
            false,
        )
    }
    .is_ok()
}

#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) fn known_as(at: &std::path::Path) -> Option<String> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{
        FILE_BASIC_INFO, FILE_ID_INFO, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ,
        FILE_SHARE_WRITE, FileBasicInfo, FileIdInfo, GetFileInformationByHandleEx,
    };

    // Attributes only: opening for its bytes would bring down a body a cloud left up there.
    let file = std::fs::OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES.0)
        .share_mode((FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE).0)
        .open(at)
        .ok()?;
    let mut info = FILE_BASIC_INFO::default();
    unsafe {
        GetFileInformationByHandleEx(
            HANDLE(file.as_raw_handle()),
            FileBasicInfo,
            (&raw mut info).cast(),
            std::mem::size_of::<FILE_BASIC_INFO>() as u32,
        )
    }
    .ok()?;
    // Two files made in one tick can share every date on ReFS; only the file id tells them apart.
    let mut id = FILE_ID_INFO::default();
    // FAT, exFAT and some shares give no id, and the change time alone still answers for a rewrite.
    let given = unsafe {
        GetFileInformationByHandleEx(
            HANDLE(file.as_raw_handle()),
            FileIdInfo,
            (&raw mut id).cast(),
            std::mem::size_of::<FILE_ID_INFO>() as u32,
        )
    }
    .is_ok();
    let named: String = if given {
        id.FileId
            .Identifier
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    } else {
        String::new()
    };
    let changed = if given || info.ChangeTime != 0 {
        info.ChangeTime
    } else {
        info.LastWriteTime
    };
    Some(format!("{changed}.{:x}.{named}", id.VolumeSerialNumber))
}

#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) fn lowered() {
    use windows::Win32::System::Threading::{
        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_LOWEST,
    };
    // SAFETY: the pseudo handle of the calling thread, which lives as long as the call.
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST) };
}

#[cfg(not(windows))]
pub(crate) fn lowered() {}

#[cfg(not(target_os = "macos"))]
pub(crate) fn translated() -> bool {
    false
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn proofread(_window: &tauri::WebviewWindow) {}

pub(crate) fn fitted(window: &tauri::WebviewWindow, seen: bool) {
    let (Ok(Some(screen)), Ok(asked), Ok(at)) = (
        window.current_monitor(),
        window.outer_size(),
        window.outer_position(),
    ) else {
        return;
    };
    let room = screen.work_area();
    if seen && (asked.width > room.size.width || asked.height > room.size.height) {
        let _ = window.maximize();
        return;
    }
    let mut width = asked.width.min(room.size.width);
    let mut height = asked.height.min(room.size.height);
    if (width, height) != (asked.width, asked.height) {
        let _ = window.set_size(tauri::PhysicalSize::new(width, height));
        if let Ok(left) = window.outer_size() {
            (width, height) = (left.width, left.height);
        }
    }
    let x = within(at.x, width, room.position.x, room.size.width);
    let y = within(at.y, height, room.position.y, room.size.height);
    if (x, y) != (at.x, at.y) {
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    }
}

pub(crate) fn within(at: i32, length: u32, start: i32, room: u32) -> i32 {
    let last = i64::from(start) + i64::from(room) - i64::from(length);
    let placed = i64::from(at).min(last).max(i64::from(start));
    i32::try_from(placed).unwrap_or(start)
}

/// What an item of a Mac's menu bar asks: leaving, or a word the window hears.
#[cfg(target_os = "macos")]
pub(crate) fn menu_heard(app: &tauri::AppHandle, event: &tauri::menu::MenuEvent) {
    if event.id() == "leave" {
        parting(app);
    }
    if event.id() == "help" {
        let _ = tauri::Emitter::emit_to(app, "main", "help", ());
    }
    if event.id() == "whole" {
        let _ = tauri::Emitter::emit_to(app, "main", "whole", ());
    }
    if event.id() == "pastePlain" {
        let _ = tauri::Emitter::emit_to(app, "main", "paste-plainly", ());
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn menued(
    app: &tauri::AppHandle,
    locale: &Option<String>,
) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{AboutMetadata, MenuItem, PredefinedMenuItem, Submenu};

    let locale = crate::native::lang(locale.as_deref());
    let leave = MenuItem::with_id(app, "leave", worded(locale, "quit"), true, Some("Cmd+Q"))?;
    let whole = MenuItem::with_id(
        app,
        "whole",
        worded(locale, "wholeDoc"),
        true,
        Some("Cmd+E"),
    )?;
    let app_menu = Submenu::with_items(
        app,
        "Tisty",
        true,
        &[
            &PredefinedMenuItem::about(app, None, Some(AboutMetadata::default()))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &leave,
        ],
    )?;
    let plain = MenuItem::with_id(
        app,
        "pastePlain",
        worded(locale, "pastePlain"),
        true,
        Some("Cmd+Alt+Shift+V"),
    )?;
    let edit = Submenu::with_items(
        app,
        worded(locale, "edit"),
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &plain,
            &PredefinedMenuItem::select_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &whole,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        worded(locale, "windowMenu"),
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::fullscreen(app, None)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;
    let guide = MenuItem::with_id(app, "help", worded(locale, "helpGuide"), true, None::<&str>)?;
    let help = Submenu::with_items(app, worded(locale, "help"), true, &[&guide])?;
    tauri::menu::Menu::with_items(app, &[&app_menu, &edit, &window, &help])
}

pub(crate) fn parting<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    use tauri::{Emitter, Manager};

    if crate::diagramming::holds_back(app) {
        return;
    }
    if app
        .state::<Leaving>()
        .0
        .swap(true, std::sync::atomic::Ordering::SeqCst)
    {
        return;
    }
    let round = app.state::<Parting>().asked_again();
    let _ = app.emit("parting", ());

    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(WINDOW_ANSWERS_WITHIN);
        if handle.state::<Parting>().leaves_alone(round) {
            leave(&handle);
        }
    });
}

#[derive(Default)]
pub(crate) struct Parting {
    asked: std::sync::atomic::AtomicU64,
    held: std::sync::atomic::AtomicU64,
}

impl Parting {
    fn asked_again(&self) -> u64 {
        self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1
    }

    fn hold(&self) {
        let round = self.asked.load(std::sync::atomic::Ordering::SeqCst);
        self.held.store(round, std::sync::atomic::Ordering::SeqCst);
    }

    fn leaves_alone(&self, round: u64) -> bool {
        self.held.load(std::sync::atomic::Ordering::SeqCst) != round
    }
}

#[tauri::command]
pub fn parting_waits(app: tauri::AppHandle, shown: Option<bool>) {
    use tauri::Manager;

    app.state::<Parting>().hold();
    if shown.unwrap_or(false) {
        crate::tray::surface(&app);
    }
}

#[tauri::command]
pub fn parting_stays(app: tauri::AppHandle) {
    use tauri::Manager;

    app.state::<Leaving>()
        .0
        .store(false, std::sync::atomic::Ordering::SeqCst);
}

/// The window answers in milliseconds and the timer above is only there for the window that
/// never answers, so the second of the two reaches an event loop that is already gone — and
/// tao panics rather than ignore it.
pub(crate) fn leave<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    use tauri::Manager;

    if app
        .state::<Departed>()
        .0
        .swap(true, std::sync::atomic::Ordering::SeqCst)
    {
        return;
    }
    crate::herald::book_before_leaving(app);
    crate::awaiting::on_leaving(app);
    app.exit(0);
}

#[derive(Default)]
pub(crate) struct Leaving(pub(crate) std::sync::atomic::AtomicBool);

#[derive(Default)]
pub(crate) struct Departed(std::sync::atomic::AtomicBool);

#[tauri::command]
pub fn parted(app: tauri::AppHandle) {
    leave(&app);
}

/// The menu's paste without formatting: the page asked first, and the window pastes for it as its own Edit menu would.
#[tauri::command]
pub fn pasted_plainly(app: tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    if let Err(e) = app.run_on_main_thread(pasted_here) {
        witness::warn(
            channel::WINDOW,
            "the paste without formatting never reached the window",
            &[("why", Fact::Why(e.to_string()))],
        );
    }
    #[cfg(not(target_os = "macos"))]
    let _ = &app;
}

/// The page's own menu pastes as the keys would, so the clipboard lands by the page's paste with every type it holds.
#[tauri::command]
pub fn menu_pasted(app: tauri::AppHandle, plainly: bool) -> bool {
    #[cfg(target_os = "macos")]
    {
        let _ = plainly;
        let sent = app.run_on_main_thread(pasted_here);
        if let Err(e) = &sent {
            witness::warn(
                channel::WINDOW,
                "the menu's paste never reached the window",
                &[("why", Fact::Why(e.to_string()))],
            );
        }
        sent.is_ok()
    }
    #[cfg(windows)]
    {
        let _ = app;
        keyed_paste(plainly)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (&app, plainly);
        false
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn keyed_paste(plainly: bool) -> bool {
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
        VIRTUAL_KEY, VK_CONTROL, VK_SHIFT, VK_V,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    let mut owner = 0u32;
    // Keys go to whichever window is in front, so they are sent only while that window is this app's.
    let ours = unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&raw mut owner));
        owner == GetCurrentProcessId()
    };
    if !ours {
        return false;
    }
    let key = |vk: VIRTUAL_KEY, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                ..Default::default()
            },
        },
    };
    let held: &[VIRTUAL_KEY] = if plainly {
        &[VK_CONTROL, VK_SHIFT]
    } else {
        &[VK_CONTROL]
    };
    let keys: Vec<INPUT> = held
        .iter()
        .map(|&one| key(one, false))
        .chain([key(VK_V, false), key(VK_V, true)])
        .chain(held.iter().rev().map(|&one| key(one, true)))
        .collect();
    let size = i32::try_from(std::mem::size_of::<INPUT>()).unwrap_or(i32::MAX);
    let sent = unsafe { SendInput(&keys, size) };
    usize::try_from(sent).is_ok_and(|sent| sent == keys.len())
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn pasted_here() {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send, sel};

    // The responder chain holds the page that has the focus, so the paste lands there with every type the clipboard has.
    unsafe {
        let shared: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if shared.is_null() {
            return;
        }
        let nobody: *mut AnyObject = std::ptr::null_mut();
        let _: bool = msg_send![shared, sendAction: sel!(paste:), to: nobody, from: nobody];
    }
}

#[derive(Default)]
pub(crate) struct Ending(std::sync::Arc<std::sync::atomic::AtomicU64>);

#[tauri::command]
pub fn kept_for_the_end(app: tauri::AppHandle, round: u64) {
    use tauri::Manager;

    app.state::<Ending>()
        .0
        .fetch_max(round, std::sync::atomic::Ordering::SeqCst);
}

/// tao ends the process inside `WM_ENDSESSION`, so the question before it is the window's only turn to keep what waits.
#[cfg(windows)]
pub(crate) fn warned_first(window: &tauri::WebviewWindow) {
    use tauri::{Emitter, Manager};

    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let app = window.app_handle().clone();
    let answered = app.state::<Ending>().0.clone();
    // From a thread of its own: an emit from this one would step into what the event loop is doing.
    let tell = Box::new(move |round: u64| {
        let app = app.clone();
        std::thread::spawn(move || {
            let _ = app.emit_to("main", "ending", round);
        });
    });
    let give_up = std::sync::Arc::new(|| {
        witness::error(
            channel::WINDOW,
            "Windows asked to close Tisty, and the window stopped answering, so it was ended",
            &[],
        );
        std::process::exit(0);
    });
    let warning = warned::Warning::new(tell, answered, WINDOW_ANSWERS_WITHIN, give_up);
    if !warned::listens(windows::Win32::Foundation::HWND(hwnd.0 as _), warning) {
        witness::warn(
            channel::WINDOW,
            "the window will not hear when Windows is about to close it",
            &[],
        );
    }
}

#[cfg(not(windows))]
pub(crate) fn warned_first(_window: &tauri::WebviewWindow) {}

#[cfg(windows)]
mod warned {
    use std::cell::Cell;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
    use std::sync::mpsc::{RecvTimeoutError, Sender, channel as told_by};
    use std::time::{Duration, Instant};

    use tisty_core::witness::{self, Fact, channel};
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, ENDSESSION_CLOSEAPP, MSG, MsgWaitForMultipleObjectsEx, PM_QS_POSTMESSAGE,
        PM_QS_SENDMESSAGE, PM_REMOVE, PeekMessageW, QS_POSTMESSAGE, QS_SENDMESSAGE,
        WM_QUERYENDSESSION,
    };

    const LOOKS_AGAIN: Duration = Duration::from_millis(20);

    pub struct Warning {
        tell: Box<dyn Fn(u64)>,
        answered: Arc<AtomicU64>,
        patience: Duration,
        give_up: Arc<dyn Fn() + Send + Sync>,
        round: Cell<u64>,
        waiting: Cell<bool>,
    }

    impl Warning {
        pub fn new(
            tell: Box<dyn Fn(u64)>,
            answered: Arc<AtomicU64>,
            patience: Duration,
            give_up: Arc<dyn Fn() + Send + Sync>,
        ) -> Self {
            Self {
                tell,
                answered,
                patience,
                give_up,
                round: Cell::new(0),
                waiting: Cell::new(false),
            }
        }

        fn heard(&self, closing: isize) {
            if self.waiting.replace(true) {
                return;
            }
            // A panic must not cross back into Windows, nor leave every later warning unheard.
            let _ = catch_unwind(AssertUnwindSafe(|| self.warned(closing)));
            self.waiting.set(false);
        }

        fn warned(&self, closing: isize) {
            let round = self.round.get() + 1;
            self.round.set(round);
            let began = Instant::now();
            let _watched = self.watched();
            (self.tell)(round);
            let answered = waited(&self.answered, round, self.patience);

            let because = match closing as u32 & ENDSESSION_CLOSEAPP {
                0 => "the_session_ends",
                _ => "a_file_is_replaced",
            };
            let facts = [
                ("for", Fact::Word(because)),
                (
                    "waited_ms",
                    Fact::Count(began.elapsed().as_millis() as usize),
                ),
            ];
            if answered {
                witness::note(
                    channel::WINDOW,
                    "Windows asked to close Tisty, and the window is done writing",
                    &facts,
                );
            } else {
                witness::warn(
                    channel::WINDOW,
                    "Windows asked to close Tisty, and the window did not finish writing in time",
                    &facts,
                );
            }
        }

        // Dropping what this returns calls it off: a message dispatched in the wait may block for good.
        fn watched(&self) -> Sender<()> {
            let (still_here, gone) = told_by::<()>();
            let give_up = Arc::clone(&self.give_up);
            let limit = self.patience * 2;
            std::thread::spawn(move || {
                if matches!(gone.recv_timeout(limit), Err(RecvTimeoutError::Timeout)) {
                    give_up();
                }
            });
            still_here
        }
    }

    // The answer returns through this thread in window messages; paint and input wait, as tao asserts its paint is not re-entered.
    #[allow(unsafe_code)]
    fn waited(answered: &AtomicU64, round: u64, patience: Duration) -> bool {
        let deadline = Instant::now() + patience;
        let mut message = MSG::default();
        while answered.load(SeqCst) < round {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            let only_the_answers = PM_REMOVE | PM_QS_POSTMESSAGE | PM_QS_SENDMESSAGE;
            if unsafe { PeekMessageW(&raw mut message, None, 0, 0, only_the_answers) }.as_bool() {
                unsafe { DispatchMessageW(&raw const message) };
                continue;
            }
            let nap = left.min(LOOKS_AGAIN).as_millis() as u32;
            let woken_by = QS_POSTMESSAGE | QS_SENDMESSAGE;
            unsafe { MsgWaitForMultipleObjectsEx(None, nap, woken_by, Default::default()) };
        }
        true
    }

    #[allow(unsafe_code)]
    unsafe extern "system" fn asked(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        warning: usize,
    ) -> LRESULT {
        if message == WM_QUERYENDSESSION {
            // Windows calls this on the window's thread, with the pointer `listens` let go of.
            unsafe { &*(warning as *const Warning) }.heard(lparam.0);
        }
        unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
    }

    /// The warning stays for good: the main window is only ever hidden, so it lasts as long as the process.
    #[allow(unsafe_code)]
    pub fn listens(hwnd: HWND, warning: Warning) -> bool {
        let warning = Box::into_raw(Box::new(warning)) as usize;
        unsafe { SetWindowSubclass(hwnd, Some(asked), 1, warning) }.as_bool()
    }
}

#[cfg(all(test, windows))]
#[allow(unsafe_code)]
mod warned_tests {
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

    use super::warned::{Warning, listens};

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
}

#[cfg(test)]
#[path = "desktop_test.rs"]
mod tests;
