use super::*;

fn offering(key: &'static str, at: &str) -> Offer {
    Offer {
        key,
        named: "",
        at: Some(PathBuf::from(at)),
    }
}

#[test]
fn a_folder_inside_a_provider_belongs_to_it() {
    let offers = vec![offering(DROPBOX, "/home/mario/Dropbox")];
    assert_eq!(
        whose(Path::new("/home/mario/Dropbox/tasks"), &offers),
        Keeper::Cloud(DROPBOX)
    );
}

#[test]
fn the_provider_folder_itself_belongs_to_it() {
    let offers = vec![offering(DROPBOX, "/home/mario/Dropbox")];
    assert_eq!(
        whose(Path::new("/home/mario/Dropbox"), &offers),
        Keeper::Cloud(DROPBOX)
    );
}

#[test]
fn a_name_that_only_starts_the_same_is_somebody_else() {
    let offers = vec![offering(DROPBOX, "/home/mario/Dropbox")];
    assert_eq!(
        whose(Path::new("/home/mario/Dropbox-old"), &offers),
        Keeper::Plain
    );
}

#[test]
fn the_closest_provider_wins_when_one_sits_inside_another() {
    let offers = vec![
        offering(DROPBOX, "/home/mario/Dropbox"),
        offering(DRIVE, "/home/mario/Dropbox/Drive"),
    ];
    assert_eq!(
        whose(Path::new("/home/mario/Dropbox/Drive/tasks"), &offers),
        Keeper::Cloud(DRIVE)
    );
}

#[test]
fn a_provider_we_could_not_find_never_claims_a_folder() {
    let offers = vec![Offer {
        key: DRIVE,
        named: "",
        at: None,
    }];
    assert_eq!(
        whose(Path::new("/home/mario/tasks"), &offers),
        Keeper::Plain
    );
}

#[test]
fn our_own_folder_hangs_from_the_one_that_was_chosen() {
    assert_eq!(
        suggested(Path::new("/home/mario/Dropbox")),
        Path::new("/home/mario/Dropbox").join(OURS)
    );
}

#[cfg(windows)]
#[test]
fn windows_does_not_read_case_and_neither_do_we() {
    let offers = vec![offering(ONEDRIVE, r"C:\Users\Mario\OneDrive")];
    assert_eq!(
        whose(Path::new(r"c:\users\mario\onedrive\tasks"), &offers),
        Keeper::Cloud(ONEDRIVE)
    );
}
