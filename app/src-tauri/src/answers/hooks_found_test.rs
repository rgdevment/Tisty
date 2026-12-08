use super::*;

#[test]
fn a_script_that_prints_its_choice_is_told_apart() {
    assert!(beside(
        "cd \"$(dirname \"$0\")\"
"
    ));
    assert!(!beside(
        "exit 0
"
    ));
}
