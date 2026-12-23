use std::ops::Deref;
use std::path::Path;

use tempfile::TempDir;

// What stands in a temp folder, always let go before it: Windows deletes no folder with a file open in it.
pub(crate) struct Housed<T> {
    inside: T,
    _folder: TempDir,
}

impl<T> Housed<T> {
    pub(crate) fn new(stands: impl FnOnce(&Path) -> T) -> Self {
        let folder = tempfile::tempdir().unwrap();
        Self {
            inside: stands(folder.path()),
            _folder: folder,
        }
    }
}

impl<T> Deref for Housed<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.inside
    }
}

#[test]
fn what_stands_in_a_folder_goes_before_the_folder_does() {
    use std::cell::Cell;

    struct Standing<'a>(std::path::PathBuf, &'a Cell<Option<bool>>);
    impl Drop for Standing<'_> {
        fn drop(&mut self) {
            self.1.set(Some(self.0.exists()));
        }
    }

    let still_there = Cell::new(None);
    let mut at = std::path::PathBuf::new();
    let housed = Housed::new(|folder| {
        at = folder.to_path_buf();
        Standing(folder.to_path_buf(), &still_there)
    });
    drop(housed);

    assert_eq!(still_there.get(), Some(true));
    assert!(!at.exists());
}
