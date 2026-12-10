use tisty_core::{State, Task, TaskId};

/// «sereno#1», «sereno: #1» and «Sereno #1» name the same message, and a second filing of one
/// is a duplicate however it was written.
pub(super) fn alike(source: &str) -> String {
    let one = source.trim().to_lowercase();
    if let Some(page) = web_page(&one) {
        return page;
    }
    let mut out = String::with_capacity(one.len());
    let mut space = false;
    for c in one.chars() {
        match c.is_whitespace() {
            true => space = !out.is_empty(),
            false => {
                if c == '#' {
                    while out.ends_with(':') || out.ends_with(' ') {
                        out.pop();
                    }
                } else if space {
                    out.push(' ');
                }
                space = false;
                out.push(c);
            }
        }
    }
    out
}

/// A link names one page whatever its anchor or closing slash; its query or a route after `#`
/// can name another page.
fn web_page(link: &str) -> Option<String> {
    let rest = link
        .strip_prefix("https://")
        .or_else(|| link.strip_prefix("http://"))?;
    let scheme = &link[..link.len() - rest.len()];
    if let Some((_, route)) = rest.split_once('#')
        && (route.contains('/') || route.starts_with('!'))
    {
        return Some(link.to_string());
    }
    let rest = rest.split('#').next().unwrap_or_default();
    let (path, query) = match rest.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (rest, None),
    };
    let mut page = format!("{scheme}{}", path.trim_end_matches('/'));
    if let Some(query) = query.filter(|one| !one.is_empty()) {
        page.push('?');
        page.push_str(query);
    }
    Some(page)
}

// Spellings of one source filed apart before they were read alike: the live one answers for all.
pub(super) fn already(state: &State, source: &str) -> Option<TaskId> {
    let want = alike(source);
    state
        .sourced
        .iter()
        .filter(|(one, _)| alike(one) == want)
        .map(|(_, id)| *id)
        .max_by_key(|id| {
            let open = state.tasks.get(id).is_some_and(Task::is_open);
            (open, !state.is_erased(*id), *id)
        })
}
