use tauri::AppHandle;

use crate::platform::{Current, Pasting};

impl Pasting for Current {
    fn pasted_plainly(&self, _app: &AppHandle) {}

    fn menu_pasted(&self, _app: &AppHandle, plainly: bool) -> bool {
        keyed_paste(plainly)
    }
}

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
