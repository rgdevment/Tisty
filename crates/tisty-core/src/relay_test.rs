use super::*;

#[test]
fn the_agent_of_this_computer_is_here() {
    let state = State::default();
    let agent = DeviceId("agent".to_string());
    let here = Here {
        agent: Some(&agent),
        machine: None,
    };
    assert_eq!(here.computer(&state, &agent), Computer::Here);
}
