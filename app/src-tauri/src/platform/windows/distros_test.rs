use super::*;

fn utf16(text: &str, bom: bool) -> Vec<u8> {
    let bom = if bom { vec![0xfeffu16] } else { Vec::new() };
    bom.into_iter()
        .chain(text.encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect()
}

fn names(all: &[&str]) -> Vec<String> {
    all.iter().map(|one| one.to_string()).collect()
}

#[test]
fn a_running_distro_is_read_from_utf16() {
    let known = names(&["Ubuntu-26.04", "Debian"]);
    let raw = utf16("Ubuntu-26.04\r\n", false);
    assert_eq!(running_in(&raw, &known), names(&["Ubuntu-26.04"]));
}

#[test]
fn a_utf16_answer_with_a_bom_is_read_too() {
    let known = names(&["Ubuntu-26.04", "Debian"]);
    let raw = utf16("Ubuntu-26.04\r\n", true);
    assert_eq!(running_in(&raw, &known), names(&["Ubuntu-26.04"]));
}

#[test]
fn only_the_known_names_of_several_running_are_kept() {
    let known = names(&["Ubuntu", "Debian"]);
    let raw = utf16("Ubuntu\r\nDocker-Desktop\r\nDebian\r\n", false);
    assert_eq!(running_in(&raw, &known), names(&["Ubuntu", "Debian"]));
}

#[test]
fn utf8_lines_are_read_too() {
    let known = names(&["Ubuntu", "Debian"]);
    assert_eq!(
        running_in(b"Ubuntu\r\nDebian\r\n", &known),
        names(&["Ubuntu", "Debian"])
    );
}

#[test]
fn a_sentence_saying_none_runs_names_nobody() {
    let known = names(&["Ubuntu"]);
    let said = "No hay distribuciones en ejecución.\r\n";
    assert!(running_in(&utf16(said, false), &known).is_empty());
    assert!(running_in(said.as_bytes(), &known).is_empty());
}

#[test]
fn nothing_said_names_nobody() {
    let known = names(&["Ubuntu"]);
    assert!(running_in(b"", &known).is_empty());
    assert!(running_in(&utf16("\r\n", true), &known).is_empty());
    assert!(running_in(&utf16("Ubuntu\r\n", false), &[]).is_empty());
}

#[test]
fn the_running_distros_are_some_of_the_known_ones_and_asking_never_hangs() {
    let known: Vec<String> = Current
        .registered()
        .into_iter()
        .map(|one| one.name)
        .collect();
    let started = std::time::Instant::now();

    let running = Current.running();

    println!("running: {running:?} of {known:?}");
    assert!(started.elapsed() < std::time::Duration::from_secs(8));
    assert!(running.iter().all(|one| known.contains(one)));
}
