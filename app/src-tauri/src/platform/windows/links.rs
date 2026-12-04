use windows::Win32::UI::Shell::{
    ASSOCF_INIT_IGNOREUNKNOWN, ASSOCF_IS_PROTOCOL, ASSOCSTR, ASSOCSTR_APPID, ASSOCSTR_EXECUTABLE,
    AssocQueryStringW,
};
use windows::core::{HSTRING, PWSTR, w};

use crate::platform::{Current, Links};

impl Links for Current {
    const CALENDAR_APP: Option<&'static str> = None;

    // A packaged app declares its scheme in its manifest and never writes HKCR, so the shell is asked instead.
    fn handles(&self, scheme: &str) -> bool {
        answered_by(
            associated(scheme, ASSOCSTR_EXECUTABLE).as_deref(),
            associated(scheme, ASSOCSTR_APPID).as_deref(),
        )
    }
}

#[allow(unsafe_code)]
fn associated(scheme: &str, asked: ASSOCSTR) -> Option<String> {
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

fn answered_by(executable: Option<&str>, packaged: Option<&str>) -> bool {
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

fn a_package(id: &str) -> bool {
    id.get(..4)
        .is_some_and(|head| head.eq_ignore_ascii_case("appx"))
        || id.contains('!')
}

#[cfg(test)]
#[path = "links_test.rs"]
mod tests;
