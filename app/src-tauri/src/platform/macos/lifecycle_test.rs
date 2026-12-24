use super::left_to_webkit;

#[test]
fn only_a_page_that_says_so_leaves_select_all_to_webkit() {
    assert!(left_to_webkit("true"));
    for said in ["false", "", "null", "\"true\"", "1"] {
        assert!(!left_to_webkit(said), "{said:?} left it to WebKit");
    }
}
