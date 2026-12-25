use super::{bare, lost_one};

#[test]
fn an_address_is_told_without_what_its_page_may_write_after_the_path() {
    let page = "http://one.localhost/ideas/index.html";
    for after in ["", "?said=a%20secret", "#a-secret", "?a=1#b?c"] {
        assert_eq!(bare(&format!("{page}{after}")), page);
    }
    assert_eq!(bare(""), "");
}

#[test]
fn a_page_is_lost_only_when_its_process_leaves_a_list_that_still_has_others() {
    let mut was = Vec::new();
    assert!(!lost_one(&mut was, vec![1, 2]));
    assert!(!lost_one(&mut was, vec![2, 1, 3]));
    assert!(!lost_one(&mut was, vec![]));
    assert!(!lost_one(&mut was, vec![1, 2, 3]));
    assert!(lost_one(&mut was, vec![1, 2]));
    assert!(!lost_one(&mut was, vec![1, 2]));
    assert!(lost_one(&mut was, vec![1, 4]));
}
