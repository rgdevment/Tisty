use super::bare;

#[test]
fn an_address_is_told_without_what_its_page_may_write_after_the_path() {
    let page = "http://one.localhost/ideas/index.html";
    for after in ["", "?said=a%20secret", "#a-secret", "?a=1#b?c"] {
        assert_eq!(bare(&format!("{page}{after}")), page);
    }
    assert_eq!(bare(""), "");
}
