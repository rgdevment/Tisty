use serde_json::Value;

use super::Refused;

pub(super) const QUOTED_UP_TO: usize = 200;

pub(super) fn clip(said: &str) -> String {
    match said.chars().count() > QUOTED_UP_TO {
        true => format!("{}…", said.chars().take(QUOTED_UP_TO).collect::<String>()),
        false => said.to_string(),
    }
}

pub(super) fn refused(said: Refused, params: &Value) -> Refused {
    match said {
        Refused::Protocol(code, why) => Refused::Protocol(code, clipped(why, params)),
        Refused::Tool(why) => Refused::Tool(clipped(why, params)),
        Refused::Unable(why) => Refused::Unable(clipped(why, params)),
        Refused::Missing(why) => Refused::Missing(clipped(why, params)),
    }
}

/// Every long text the call carried is cut where the refusal repeats it, however it was quoted.
pub(super) fn clipped(why: String, params: &Value) -> String {
    let mut long = Vec::new();
    gathered(params, &mut long);
    long.sort_by_key(|one| std::cmp::Reverse(one.len()));
    long.dedup();
    let mut why = why;
    for one in long {
        for (form, cut) in forms(one) {
            if why.contains(form.as_str()) {
                why = why.replace(form.as_str(), &cut);
            }
        }
    }
    why
}

fn gathered<'a>(said: &'a Value, into: &mut Vec<&'a str>) {
    match said {
        Value::String(one) if one.chars().count() > QUOTED_UP_TO => into.push(one),
        Value::Array(all) => all.iter().for_each(|one| gathered(one, into)),
        Value::Object(all) => all.values().for_each(|one| gathered(one, into)),
        _ => {}
    }
}

fn forms(said: &str) -> Vec<(String, String)> {
    let trimmed = said.trim();
    let lower = trimmed.to_lowercase();
    [said, trimmed, lower.as_str()]
        .into_iter()
        .filter(|one| one.chars().count() > QUOTED_UP_TO)
        .flat_map(|one| {
            let cut = clip(one);
            [
                (format!("{one:?}"), format!("{cut:?}")),
                (one.to_string(), cut),
            ]
        })
        .collect()
}

#[cfg(test)]
#[path = "quoting_test.rs"]
mod tests;
