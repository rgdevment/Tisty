use super::*;

/// As macOS keeps folders, so what is told of them is tried on every system.
pub const MAC: Guard = Guard {
    home: &["Documents", "Library/CloudStorage/*"],
    drives: "/Volumes",
    refuses_with: 1,
};

fn doors(guard: Option<Guard>, book: &Path, look: fn(&Path) -> std::io::Result<()>) -> Doors {
    Doors {
        guard,
        book: book.join(ASKED),
        look,
    }
}

/// A system that keeps nothing: only what the disk itself says.
pub fn open() -> Doors {
    doors(None, Path::new("nowhere"), |at| {
        std::fs::read_dir(at).map(|_| ())
    })
}

/// A Mac whose person said no: `book` holds what was asked for.
pub fn barring(book: &Path) -> Doors {
    doors(Some(MAC), book, |_| Err(refusal(1)))
}

/// A Mac whose person said yes.
pub fn letting(book: &Path) -> Doors {
    doors(Some(MAC), book, |_| Ok(()))
}

/// A Mac where the folder is not there.
pub fn missing(book: &Path) -> Doors {
    doors(Some(MAC), book, |_| Err(ErrorKind::NotFound.into()))
}

/// A Mac nobody may look into: a test that reaches the disk there fails.
pub fn untouched(book: &Path) -> Doors {
    doors(Some(MAC), book, |at| {
        panic!("{} was looked into", at.display())
    })
}

pub fn refusal(code: i32) -> Error {
    Error::from_raw_os_error(code)
}

/// Closed for real by its own permissions, as each system closes a folder, and opened again when dropped.
pub struct Shut(PathBuf);

impl Shut {
    pub fn at(place: &Path) -> Self {
        assert!(close(place, true));
        Self(place.to_owned())
    }
}

impl Drop for Shut {
    fn drop(&mut self) {
        close(&self.0, false);
    }
}

#[cfg(unix)]
fn close(at: &Path, shut: bool) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let mode = if shut { 0o000 } else { 0o700 };
    std::fs::set_permissions(at, std::fs::Permissions::from_mode(mode)).is_ok()
}

#[cfg(windows)]
fn close(at: &Path, shut: bool) -> bool {
    let everyone = match shut {
        true => ["/deny", "*S-1-1-0:(RD)"],
        false => ["/remove:d", "*S-1-1-0"],
    };
    std::process::Command::new("icacls")
        .arg(at)
        .args(everyone)
        .output()
        .is_ok_and(|ran| ran.status.success())
}
