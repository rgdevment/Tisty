use crate::platform::{Current, Roots};

impl Roots for Current {
    const FILLS: bool = false;

    // Those it turned down are already left out of the ones it gives.
    fn turned_down(&self) -> Vec<Vec<u8>> {
        Vec::new()
    }
}
