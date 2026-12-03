use super::{read_from, write_to};

use super::*;

#[test]
fn the_registry_keeps_a_value_longer_than_nsis_could_read() {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};

    let at = r"Software\Tisty\PathRoundTrip";
    let (_key, _) = winreg::RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey_with_flags(at, KEY_WRITE)
        .unwrap();

    let long: String = (0..30)
        .map(|i| format!(r"C:\Users\Someone\Program directory number {i}"))
        .collect::<Vec<_>>()
        .join(";");
    assert!(long.len() > 1024);

    write_to(at, &long).unwrap();
    assert_eq!(read_from(at).unwrap(), long, "the registry lost part of it");

    let _ = winreg::RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(at);
    let _ = winreg::RegKey::predef(HKEY_CURRENT_USER).delete_subkey(r"Software\Tisty");
}
