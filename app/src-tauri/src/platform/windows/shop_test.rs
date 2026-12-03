use super::of_the_queue;
use crate::shop::Shelf;

#[test]
fn only_what_quitting_tisty_will_not_clear_counts_as_paused() {
    use windows::Services::Store::{
        StoreQueueItemExtendedState as Reason, StoreQueueItemState as State,
    };

    for reason in [
        Reason::Paused,
        Reason::PausedLowBattery,
        Reason::PausedWiFiRequired,
    ] {
        assert_eq!(of_the_queue(State::Paused, reason), Shelf::Paused);
    }
    for reason in [Reason::PausedPackagesInUse, Reason::PausedReadyToInstall] {
        assert_eq!(of_the_queue(State::Paused, reason), Shelf::Queued);
    }
    assert_eq!(
        of_the_queue(State::Active, Reason::ActiveDownloading),
        Shelf::Queued
    );
}
