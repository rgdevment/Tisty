use super::*;

#[test]
fn the_material_needs_both_the_person_and_the_system() {
    let backing = Backing::default();
    assert!(!backing.wanted(true), "nothing is chosen until it is read");
    backing.chosen.store(true, Ordering::Release);
    assert!(backing.wanted(true));
    assert!(!backing.wanted(false));
    backing.chosen.store(false, Ordering::Release);
    assert!(!backing.wanted(true));
}
