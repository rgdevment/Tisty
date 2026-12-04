//! A real store in a temporary home, with the state its writer sees, for tests that set the store
//! against a plain model of what it should hold.

use proptest::test_runner::Config as Cases;
use tempfile::TempDir;
use tisty_core::{Config, DeviceId, Op, Paths, State, Store};

pub struct Rig {
    home: TempDir,
    pub paths: Paths,
    pub device: DeviceId,
    store: Option<Store>,
    /// What the writer sees: every event it appends, applied as it goes.
    pub live: State,
}

impl Rig {
    pub fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let paths = Paths::new(home.path().join("data"), home.path().join("config"));
        let config = Config::load_or_init(&paths).unwrap();
        let store = Store::open(paths.store(), config.device_id.clone()).unwrap();
        Self {
            home,
            paths,
            device: config.device_id,
            store: Some(store),
            live: State::default(),
        }
    }

    pub fn write(&mut self, ops: Vec<Op>) {
        if ops.is_empty() {
            return;
        }
        for event in self.store.as_mut().unwrap().append_batch(ops).unwrap() {
            self.live.apply(&event);
        }
    }

    /// The log as the disk holds it, replayed from nothing.
    pub fn on_disk(&self) -> State {
        State::replay(&tisty_core::store::read_all(self.paths.store()).unwrap())
    }

    /// The store closed and opened again, as the next run of the program finds it.
    pub fn reopened(&mut self) -> State {
        self.store = None;
        let again = Store::open(self.paths.store(), self.device.clone()).unwrap();
        let state = State::replay(&again.read_all().unwrap());
        self.store = Some(again);
        state
    }

    /// Everything the run made lives in the data or the config folder, and nowhere else.
    pub fn stays_inside(&self) {
        let mut found: Vec<String> = std::fs::read_dir(self.home.path())
            .unwrap()
            .map(|one| one.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        found.sort();
        assert_eq!(found, ["config", "data"], "something was written outside");
    }
}

/// Few cases by default so a run stays short; `PROPTEST_CASES` asks for more.
pub fn cases() -> Cases {
    let mut config = Cases {
        failure_persistence: None,
        ..Cases::default()
    };
    if std::env::var_os("PROPTEST_CASES").is_none() {
        config.cases = 24;
    }
    config
}
