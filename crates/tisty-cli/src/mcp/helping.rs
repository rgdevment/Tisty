use serde_json::Value;

use super::jsonrpc::said_alone;

fn page_of(lang: &str, topic: &str) -> Option<&'static tisty_help::Page> {
    let slug = if topic == "index" { "" } else { topic };
    tisty_help::found(lang, slug).or_else(|| {
        let other = tisty_help::TONGUES.iter().find_map(|(_, pages)| {
            pages
                .iter()
                .find(|one| one.slug().eq_ignore_ascii_case(slug.trim()))
        })?;
        tisty_help::pages(lang)
            .iter()
            .find(|one| one.order == other.order)
    })
}

fn indexed(lang: &str) -> String {
    let mut out = String::from(
        "How Tisty itself works, from the pages its own Help and tisty.app show: tasks, documents, \
         sync, encryption, assistants, shortcuts. Ask `workspace_guide` (`kind: \"help\"`) with a \
         `topic` for one page. A link written help:<topic> names another page to ask for.\n",
    );
    let mut section = "";
    for one in tisty_help::pages(lang).iter().filter(|one| one.order > 0) {
        if one.section != section {
            section = one.section;
            out.push_str(&format!("\n{section}:\n"));
        }
        out.push_str(&format!("- {}: {}\n", one.slug(), one.title()));
    }
    out
}

pub(super) fn help(args: &Value) -> Value {
    let lang = args["lang"].as_str().unwrap_or("en");
    let asked = args["topic"].as_str();
    let said = match asked {
        None => indexed(lang),
        Some(topic) => match page_of(lang, topic) {
            Some(page) => format!("# {}\n{}", page.title(), page.readable(lang)),
            None => format!(
                "No topic is called {:?}.\n\n{}",
                super::quoting::clip(topic),
                indexed(lang)
            ),
        },
    };
    said_alone(said)
}

#[cfg(test)]
#[path = "helping_test.rs"]
mod tests;
