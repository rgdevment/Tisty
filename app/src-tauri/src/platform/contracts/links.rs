/// Who answers a link. Opening it, and which schemes open, stay common.
pub trait Links {
    const CALENDAR_APP: Option<&'static str>;
    /// `false` is "nobody answers it", and the link goes to the browser.
    fn handles(&self, scheme: &str) -> bool;
}
