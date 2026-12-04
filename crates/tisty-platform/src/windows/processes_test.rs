use std::process::Command;

use super::System;
use crate::{Interpreters, conformance};

#[test]
fn processes_keep_the_contract() {
    let mut long = Command::new("ping");
    long.args(["-n", "30", "127.0.0.1"]);

    conformance::processes(&System, long);
}

#[test]
fn powershell_runs_past_the_execution_policy() {
    assert_eq!(System::POWERSHELL_ARGS, ["-ExecutionPolicy", "Bypass"]);
}
