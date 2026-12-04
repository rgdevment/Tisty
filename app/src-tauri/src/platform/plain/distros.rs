//! What `wsl.exe` says is running, read without asking Windows.

/// `wsl.exe` answers in UTF-16 and says «none running» in the system's language, so only known names count.
pub(crate) fn running_in(raw: &[u8], known: &[String]) -> Vec<String> {
    let bare = raw.strip_prefix(&[0xFF, 0xFE]).unwrap_or(raw);
    let (pairs, odd) = bare.as_chunks::<2>();
    let wide = odd.is_empty() && pairs.iter().all(|pair| pair[1] == 0);
    let said = match wide {
        true => {
            let units: Vec<u16> = pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
            String::from_utf16_lossy(&units)
        }
        false => String::from_utf8_lossy(raw).into_owned(),
    };
    said.lines()
        .map(|line| line.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}'))
        .filter(|line| known.iter().any(|one| one == line))
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
#[path = "distros_test.rs"]
mod tests;
