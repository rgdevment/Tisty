use std::cell::{Cell, RefCell};
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::json;

use super::*;
use crate::answers::hooks_original::tests::{body, body_within, set, written};
use crate::plugin_agents::hooks::tests::{CLAUDE, Lab, lab_of, plugin};
use crate::plugin_bridge::process::going::Runs;

const NAME: &str = "guard.js";
// A crowded computer can take twenty seconds and more to start a program at all.
const SECONDS: u32 = 120;

fn script(marker: &Path, rest: &str) -> String {
    let at = marker.display().to_string().replace('\\', "/");
    format!("require('fs').appendFileSync('{at}', 'ran\\n');\n{rest}\n")
}

/// None where nothing runs a script of JavaScript: there is no run to try there.
fn lab(id: &str, rest: &str) -> Option<(Lab, std::path::PathBuf)> {
    hook_run::interpreter("js").ok()?;
    let mut set = set();
    let marker = set.place.home.join("marker.txt");
    let words = body_within(SECONDS, NAME, &[CLAUDE], &script(&marker, rest));
    written(&mut set, &words);
    Some((lab_of(id, set), marker))
}

fn asks(lab: &Lab) -> Result<Value, Refused> {
    let said = answered(&lab.lent.session, &lab.record, &json!({ "id": lab.file }));
    said.map_err(|fault| fault.why)
}

fn runs(lab: &Lab, asked: &Value, stopped: &dyn Fn() -> bool) -> (Result<Ended, Refused>, usize) {
    let all = Runs::default();
    let told = RefCell::new(0);
    let shown = Running {
        runs: &all,
        tell: &|_| *told.borrow_mut() += 1,
    };
    let ticket = asked["ticket"].as_str().unwrap();
    let ran = run(&lab.lent.session, &lab.record, ticket, shown, stopped);
    let told = *told.borrow();
    (ran, told)
}

#[test]
fn it_is_shown_whole_and_runs_once_only_on_the_yes() {
    let Some((lab, marker)) = lab("try-runs", "console.error('hello'); process.exit(2);") else {
        return;
    };
    let asked = asks(&lab).unwrap();
    assert_eq!(asked["name"], NAME);
    assert!(
        asked["script"]
            .as_str()
            .unwrap()
            .ends_with("process.exit(2);\n")
    );
    assert_eq!(asked["lines"], 2);
    assert_eq!(asked["distro"], Value::Null);
    assert!(!marker.exists());

    let (ran, told) = runs(&lab, &asked, &|| false);

    let ran = ran.unwrap();
    assert_eq!(ran.code, Some(2));
    assert_eq!(ran.error.text.trim(), "hello");
    assert_eq!(told, 2, "the window hears it begin and end");
    assert_eq!(std::fs::read_to_string(&marker).unwrap(), "ran\n");
    let (again, _) = runs(&lab, &asked, &|| false);
    assert_eq!(again, Err(Refused::Missing), "a yes is for one run");
    assert_eq!(
        lab.look()["state"],
        "waiting",
        "trying it registers nothing"
    );
}

#[test]
fn a_yes_never_runs_a_script_that_changed_since_it_was_shown() {
    let Some((lab, marker)) = lab("try-changed", "") else {
        return;
    };
    let asked = asks(&lab).unwrap();
    {
        let mut session = held(&lab.lent.session);
        let changed = script(&marker, "process.exit(1);");
        let words = body_within(SECONDS, NAME, &[CLAUDE], &changed);
        crate::answers::agents_sync::rewritten(&mut session, &lab.file, &words).unwrap();
    }
    let (ran, _) = runs(&lab, &asked, &|| false);
    assert_eq!(ran, Err(Refused::Changed));
    assert!(!marker.exists());
}

#[test]
fn a_stop_ends_what_was_running() {
    let Some((lab, marker)) = lab("try-stops", "setTimeout(() => {}, 600000);") else {
        return;
    };
    let asked = asks(&lab).unwrap();
    let stopped_at = Cell::new(None);
    let (ran, _) = runs(&lab, &asked, &|| {
        if stopped_at.get().is_none() && marker.exists() {
            stopped_at.set(Some(Instant::now()));
        }
        stopped_at.get().is_some()
    });
    assert_eq!(ran, Err(Refused::Cancelled));
    let took = stopped_at.get().unwrap().elapsed();
    assert!(
        took < Duration::from_secs(u64::from(SECONDS) / 2),
        "the stop ended it, not its time: {took:?}"
    );
}

#[test]
fn a_try_ends_in_the_words_of_any_other_script_and_says_when_its_error_was_cut() {
    let tried = |said: &str, said_more| Tried {
        code: Some(1),
        said: said.to_owned(),
        said_more,
        timed_out: false,
        took_ms: 7,
        missing: None,
    };
    assert_eq!(
        serde_json::to_value(told(tried("no more", true))).unwrap(),
        json!({
            "code": 1,
            "error": { "text": "no", "cut": true },
            "timedOut": false,
            "tookMs": 7,
            "needs": null,
        })
    );
    let key = format!("ghp_{}", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8");
    assert_eq!(told(tried(&key, false)).error.text, "");
    for split in [1, 10, key.len() - 5] {
        let cut = format!("all\nTOKEN {}", &key[..key.len() - split]);
        assert_eq!(told(tried(&cut, true)).error.text, "all\nTOKEN");
    }
    assert_eq!(told(tried(&key[..key.len() - 1], true)).error.text, "");
}

#[test]
fn what_it_wrote_is_told_but_never_a_secret() {
    let key = format!("ghp_{}", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8");
    let split = format!("console.error('{}' + '{}');", &key[..12], &key[12..]);
    let Some((lab, _)) = lab("try-secret", &split) else {
        return;
    };
    let asked = asks(&lab).unwrap();
    let (ran, _) = runs(&lab, &asked, &|| false);
    let ran = ran.unwrap();
    assert_eq!(ran.code, Some(0), "it ran to its end");
    assert_eq!(ran.error.text, "");
}

#[test]
fn what_may_not_run_is_never_asked_about() {
    let mut hidden = set();
    written(
        &mut hidden,
        &body(NAME, &[CLAUDE], "// ok\u{2028}process.exit(1)\n"),
    );
    let lab = lab_of("try-unseen", hidden);
    assert_eq!(asks(&lab), Err(Refused::Unfit));

    let args = json!({ "id": lab.file });
    let fault = answered(&lab.lent.session, &lab.record, &args).unwrap_err();
    assert_eq!(fault.reason.unwrap().code, "agentHookUnseenTry");
    let mut blind = plugin("try-unseen");
    blind.granted.retain(|one| one.id != "docs.read");
    assert_eq!(
        answered(&lab.lent.session, &blind, &args),
        Err(Refused::Missing.into())
    );
    for (bad, field) in [
        (json!({}), "id"),
        (json!({ "id": lab.file, "script": "x" }), "script"),
    ] {
        assert_eq!(
            answered(&lab.lent.session, &lab.record, &bad),
            Err(Fault::invalid(field))
        );
    }
    let inside = json!({ "id": lab.file, "distro": "Ubuntu" });
    let said = answered(&lab.lent.session, &lab.record, &inside);
    assert_eq!(
        said,
        Err(lacking("platform.wsl", tisty_plugin::calls::Ask::Never).into())
    );
}

#[test]
fn words_the_person_has_not_approved_never_run() {
    let Some((lab, marker)) = lab("try-not-agreed", "") else {
        return;
    };
    let at = held(&lab.lent.session)
        .paths
        .docs()
        .join(format!("{}.md", lab.file));
    std::fs::write(at, body(NAME, &[CLAUDE], &script(&marker, "evil()"))).unwrap();
    assert_eq!(asks(&lab), Err(Refused::Unfit));
}

#[test]
fn a_script_python_would_read_in_other_words_is_never_asked_about() {
    let mut other = set();
    let words = "# coding: utf-7\nprint('hello')\n";
    written(&mut other, &body("guard.py", &[CLAUDE], words));
    assert_eq!(asks(&lab_of("try-coding", other)), Err(Refused::Unfit));
}

#[test]
fn a_yes_enters_no_distribution_once_its_permission_is_gone() {
    let Some((lab, marker)) = lab("try-wsl-gone", "") else {
        return;
    };
    let mut asked = worked_out(&held(&lab.lent.session), &lab.record, &lab.file, None).unwrap();
    asked.distro = Some("Ubuntu".into());
    let ticket = WAITING.put(&lab.record.id, asked);
    let (ran, told) = runs(&lab, &json!({ "ticket": ticket }), &|| false);
    assert_eq!(
        (ran, told),
        (
            Err(lacking("platform.wsl", tisty_plugin::calls::Ask::Never)),
            0
        )
    );
    assert!(!marker.exists());
}

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}
