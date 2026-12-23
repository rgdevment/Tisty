use super::*;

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
        there: |_| true,
    }
}

pub const TISTY: &str = ".tisty";

pub fn in_tisty(at: &Path) -> bool {
    at.components().any(|one| one.as_os_str() == TISTY)
}

pub fn open() -> Doors {
    doors(None, Path::new("nowhere"), |at| {
        std::fs::read_dir(at).map(|_| ())
    })
}

pub fn barring(book: &Path) -> Doors {
    doors(Some(MAC), book, |_| Err(refusal(1)))
}

pub fn letting(book: &Path) -> Doors {
    doors(Some(MAC), book, |_| Ok(()))
}

pub fn missing(book: &Path) -> Doors {
    Doors {
        there: |_| false,
        ..doors(Some(MAC), book, |_| Err(ErrorKind::NotFound.into()))
    }
}

pub fn shut_on_top(book: &Path) -> Doors {
    doors(Some(MAC), book, |at| match at.ends_with("Documents") {
        true => Err(refusal(1)),
        false => Ok(()),
    })
}

pub fn shut_inside(book: &Path) -> Doors {
    doors(Some(MAC), book, |at| match at.ends_with("shut") {
        true => Err(ErrorKind::PermissionDenied.into()),
        false => Ok(()),
    })
}

pub fn untouched(book: &Path) -> Doors {
    doors(Some(MAC), book, |at| {
        panic!("{} was looked into", at.display())
    })
}

pub fn refusal(code: i32) -> Error {
    Error::from_raw_os_error(code)
}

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
