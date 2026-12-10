use super::*;

#[test]
fn the_hybrid_goes_first_and_the_classical_stay_behind() {
    let names: Vec<NamedGroup> = provider().kx_groups.iter().map(|g| g.name()).collect();
    assert_eq!(names.first(), Some(&FIRST));
    assert!(names.contains(&NamedGroup::X25519), "{names:?}");
    assert_eq!(
        names.iter().filter(|n| **n == FIRST).count(),
        1,
        "{names:?}"
    );
}
