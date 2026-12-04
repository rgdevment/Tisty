use std::process::Command;

use crate::{Current, conformance};

#[test]
fn processes_keep_the_contract() {
    let mut long = Command::new("/bin/sh");
    long.args(["-c", "sleep 30 & sleep 30"]);

    conformance::processes(&Current, long);
}
