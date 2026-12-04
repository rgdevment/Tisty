use crate::platform::{Current, Updates};
use crate::waking::HUSHED;

#[allow(unsafe_code)]
fn reopens_with() -> (String, u32) {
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

#[test]
fn windows_is_told_how_to_reopen_a_copy_and_for_nothing_but_being_replaced() {
    const ONLY_TO_BE_REPLACED: u32 = 1 | 2 | 8;

    Current.returns(false).unwrap();
    assert_eq!(reopens_with(), (HUSHED.to_string(), ONLY_TO_BE_REPLACED));

    Current.returns(true).unwrap();
    assert_eq!(reopens_with(), (String::new(), ONLY_TO_BE_REPLACED));
}

#[test]
fn nothing_is_mounted_anywhere_but_a_mac() {
    assert!(!Current.mounted(Some(std::path::Path::new("/Volumes/Tisty/Tisty.app"))));
}
