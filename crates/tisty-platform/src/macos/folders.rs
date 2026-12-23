use std::path::PathBuf;

use super::System;
use crate::Folders;
use crate::contracts::folders::window_homes_of_the_user;

impl Folders for System {
    fn window_homes(&self, id: &str) -> Vec<PathBuf> {
        let mut all = window_homes_of_the_user(id);
        if let Some(library) = self.home().map(|home| home.join("Library")) {
            all.extend(["WebKit", "HTTPStorages"].map(|one| library.join(one).join(id)));
            all.extend([
                library
                    .join("HTTPStorages")
                    .join(format!("{id}.binarycookies")),
                library
                    .join("Saved Application State")
                    .join(format!("{id}.savedState")),
            ]);
        }
        all
    }
}

#[cfg(test)]
#[path = "folders_test.rs"]
mod tests;
