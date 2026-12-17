use super::*;

#[test]
fn every_kind_reads_back_from_its_word() {
    for making in Making::ALL {
        assert_eq!(Making::read(making.word()), Some(making));
    }
}
