use super::{approves, ours, shelved_as};
use std::path::Path;

const EXE: &str = r"C:\Program Files\Tisty\Tisty.exe";

#[test]
fn the_quoted_program_is_read_apart_from_its_arguments() {
    assert!(ours(&format!("\"{EXE}\" --hushed"), Path::new(EXE)));
}

#[test]
fn a_program_written_without_quotes_keeps_the_spaces_in_its_folder() {
    assert!(ours(EXE, Path::new(EXE)));
}

#[test]
fn a_program_without_quotes_is_read_apart_from_its_arguments() {
    let at = r"C:\Tisty\Tisty.exe";
    assert!(ours(&format!("{at} --hushed"), Path::new(at)));
}

#[test]
fn windows_does_not_mind_the_case_of_the_program() {
    assert!(ours(&format!("\"{}\"", EXE.to_lowercase()), Path::new(EXE)));
}

#[test]
fn an_entry_left_by_another_copy_is_not_this_one() {
    assert!(!ours(
        r#""C:\Users\Someone\Tisty\Tisty.exe" --hushed"#,
        Path::new(EXE)
    ));
}

#[test]
fn an_empty_entry_claims_nothing() {
    assert!(!ours("   ", Path::new(EXE)));
}

#[test]
fn an_entry_the_task_manager_turned_off_is_held_by_windows_and_does_not_wake() {
    let held = shelved_as(true, false);
    assert!(!held.wakes);
    assert!(held.theirs);

    let free = shelved_as(true, true);
    assert!(free.wakes);
    assert!(!free.theirs);

    let none = shelved_as(false, false);
    assert!(!none.wakes);
    assert!(!none.theirs);
}

#[test]
fn the_task_manager_says_disabled_with_a_two_or_a_three() {
    assert!(!approves(&[2, 0, 0, 0]));
    assert!(!approves(&[3, 0, 0, 0]));
    assert!(approves(&[0, 0, 0, 0]));
    assert!(approves(&[6, 0, 0, 0]));
    assert!(approves(&[]));
}
