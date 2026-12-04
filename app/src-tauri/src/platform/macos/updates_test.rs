use crate::platform::{Current, Updates};

const APP: &str = "/Applications/Tisty.app/Contents/MacOS/tisty";

#[test]
fn a_copy_still_inside_its_disk_image_knows_it_cannot_replace_itself() {
    let at = std::path::Path::new("/Volumes/Tisty/Tisty.app/Contents/MacOS/tisty");

    assert!(Current.mounted(Some(at)));
    assert!(!Current.mounted(Some(std::path::Path::new(APP))));
    assert!(!Current.mounted(None));
}
