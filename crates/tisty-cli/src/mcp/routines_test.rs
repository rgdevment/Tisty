use super::*;

#[test]
fn a_cadence_reads_as_the_schema_words_it() {
    let read = |said| cadence_read(said).map(|(c, f)| (c.every, c.unit, f));
    assert_eq!(read("week"), Some((1, Unit::Week, From::Due)));
    assert_eq!(read("2 weeks"), Some((2, Unit::Week, From::Due)));
    assert_eq!(read("Month after done"), Some((1, Unit::Month, From::Done)));
    assert_eq!(read("3 days after done"), Some((3, Unit::Day, From::Done)));
    assert_eq!(read("0 days"), None);
    assert_eq!(read("fortnight"), None);
    assert_eq!(read("2 weeks or so"), None);
}
