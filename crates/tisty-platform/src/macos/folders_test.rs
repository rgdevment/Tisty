use super::System;
use crate::Folders;

#[test]
fn what_the_system_keeps_beside_the_folders_of_the_window_is_named_too() {
    let library = System.home().unwrap().join("Library");
    let all = System.window_homes("app.example");

    for kept in [
        "WebKit/app.example",
        "HTTPStorages/app.example",
        "HTTPStorages/app.example.binarycookies",
        "Saved Application State/app.example.savedState",
    ] {
        assert!(all.contains(&library.join(kept)), "{kept} is left out");
    }
}
