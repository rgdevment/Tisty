use htmd::element_handler::{HandlerResult, Handlers};
use htmd::node::Node;
use htmd::options::{BulletListMarker, HrStyle, Options};
use htmd::{Element, HtmlToMarkdown};
use std::sync::{Arc, Mutex, PoisonError};

use super::pasted::{Arrived, kids};

pub(super) const SKIPPED: [&str; 11] = [
    "script", "style", "head", "noscript", "template", "iframe", "object", "embed", "button",
    "select", "textarea",
];

// A page copied from anywhere may nest without end; past this, walking it would overflow the stack.
const NESTED_AT_MOST: usize = 256;

// Parsing slows with the square of the nesting, so a page far past the limit is turned away before it is read.
const OPENED_AT_MOST: usize = 2048;
const SHUT_ALONE: [&str; 21] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr", "p", "li", "dt", "dd", "tr", "td", "th", "option",
];

fn opened_past(html: &str, most: usize) -> bool {
    let mut depth = 0usize;
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        rest = &rest[at + 1..];
        let shut = rest.starts_with('/');
        let name: String = rest
            .trim_start_matches('/')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase();
        let ends = rest.find('>').unwrap_or(rest.len());
        if name.is_empty() || SHUT_ALONE.contains(&name.as_str()) || rest[..ends].ends_with('/') {
            continue;
        }
        if shut {
            depth = depth.saturating_sub(1);
            continue;
        }
        depth += 1;
        if depth > most {
            return true;
        }
    }
    false
}

fn deeper_than(tree: &Node, most: usize) -> bool {
    let mut waiting = vec![(tree.clone(), 0usize)];
    while let Some((node, depth)) = waiting.pop() {
        if depth > most {
            return true;
        }
        waiting.extend(kids(&node).map(|child| (child, depth + 1)));
    }
    false
}

/// A page or a document brought in as a file, said in Markdown by what its tags say.
pub fn from_html(html: &str) -> String {
    converted(html, false)
}

/// What a clipboard's html says, read by what it holds: Markdown typed into a chat, a terminal, a code editor or a page.
pub fn from_pasted_html(html: &str) -> String {
    converted(html, true)
}

fn converted(html: &str, pasted: bool) -> String {
    if opened_past(html, OPENED_AT_MOST) {
        return String::new();
    }
    let html = broken(html);
    let html = super::lists::listed(&html);
    // A file Tisty made says its day under the title; it comes back as the day the document speaks of.
    let day: Arc<Mutex<Option<String>>> = Arc::default();
    let found = Arc::clone(&day);
    let converter = HtmlToMarkdown::builder()
        .options(Options {
            bullet_list_marker: BulletListMarker::Dash,
            ul_bullet_spacing: 1,
            ol_number_spacing: 1,
            hr_style: HrStyle::Dashes,
            ..Options::default()
        })
        .skip_tags(SKIPPED.to_vec())
        .add_handler(vec!["mark"], marked)
        .add_handler(vec!["u", "ins"], underlined)
        .add_handler(vec!["span", "font"], painted)
        .add_handler(vec!["details"], folded)
        .add_handler(vec!["b"], bolded)
        .add_handler(vec!["img"], pictured)
        .add_handler(vec!["hr"], |_: &dyn Handlers, _: &Element| {
            Some(HandlerResult::from("\n\n---\n\n"))
        })
        // A break kept as `<br>` arrives as Tisty's own line break or blank line, as one typed in Markdown does.
        .add_handler(vec!["br"], |_: &dyn Handlers, _: &Element| {
            Some(HandlerResult::from("<br>"))
        })
        .add_handler(vec!["summary"], |_: &dyn Handlers, _: &Element| {
            Some(HandlerResult::from(""))
        })
        .add_handler(
            vec!["p"],
            move |handlers: &dyn Handlers, element: &Element| {
                // The lock is let go before the paragraph's words are walked, which may hold a paragraph of their own.
                let took = !pasted && {
                    let mut taken = found.lock().unwrap_or_else(PoisonError::into_inner);
                    let day = taken.is_none().then(|| dateline_of(element.node)).flatten();
                    let took = day.is_some();
                    if took {
                        *taken = day;
                    }
                    took
                };
                match took {
                    true => None,
                    false => handlers.fallback(element),
                }
            },
        )
        .build();
    let Ok(tree) = converter.html_to_tree(&html) else {
        return String::new();
    };
    // Reading the tree walks it by recursion; nothing is said, and the page lands the plain text instead.
    if deeper_than(&tree.root(), NESTED_AT_MOST) {
        return String::new();
    }
    // A file says what it is by its tags; only a clipboard needs reading for what was meant.
    if !pasted {
        let said = evened(&converter.convert(&tree).unwrap_or_default());
        let day = day.lock().unwrap_or_else(PoisonError::into_inner).take();
        return match day {
            Some(day) if !dated(&said) => tisty_markdown::front::with_field(&said, "date", &day),
            _ => said,
        };
    }
    match super::pasted::arrived(&tree.root()) {
        Arrived::Laid(said) | Arrived::Written(said) => said,
        Arrived::Formatted => evened(&converter.convert(&tree).unwrap_or_default()),
    }
}

// Only the line a Tisty export writes: `p.dateline` with a calendar day, right under the page's title.
fn dateline_of(node: &Node) -> Option<String> {
    let marked = node
        .attr("class")
        .is_some_and(|one| one.split_ascii_whitespace().any(|name| name == "dateline"));
    if !marked {
        return None;
    }
    // The sheet's TITLED: the page's first block, a heading up to the third or a paragraph, or one classed as its title.
    let title = elements_before(node).next()?;
    let first = elements_before(&title).next().is_none()
        && matches!(title.tag_name(), Some("h1" | "h2" | "h3" | "p"));
    let classed = |one: &Node| {
        one.attr("class")
            .is_some_and(|said| said.split_ascii_whitespace().any(|name| name == "title"))
    };
    if !first && !classed(&title) {
        return None;
    }
    let day = node.attr("data-day")?;
    crate::leaving_word::calendar_day(&day).map(|day| day.to_string())
}

fn elements_before<'a>(node: &Node<'a>) -> impl Iterator<Item = Node<'a>> {
    std::iter::successors(node.prev_sibling(), Node::prev_sibling)
        .filter(|one| one.tag_name().is_some())
}

// A date the file already gives in its properties is the one that stands.
fn dated(said: &str) -> bool {
    tisty_markdown::front::fields(said)
        .iter()
        .any(|one| one.key.eq_ignore_ascii_case("date"))
}

// A gap held with no-break spaces arrives as plain ones, a line of them alone as a blank line; at a line's start they stay, or four would make code.
fn evened(said: &str) -> String {
    said.split('\n')
        .map(|line| {
            let words = line.trim_start_matches([' ', '\u{a0}']);
            let lead = &line[..line.len() - words.len()];
            match words.is_empty() && lead.contains('\u{a0}') {
                true => tisty_markdown::BLANK.to_string(),
                false => format!("{lead}{}", words.replace('\u{a0}', " ")),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const TURNS: [&str; 4] = [
    "page-break-before:always",
    "page-break-after:always",
    "break-before:page",
    "break-after:page",
];

fn named(rest: &str, name: &str) -> bool {
    let bytes = rest.as_bytes();
    bytes
        .get(..name.len())
        .is_some_and(|said| said.eq_ignore_ascii_case(name.as_bytes()))
        && bytes
            .get(name.len())
            .is_some_and(|next| *next == b'>' || *next == b'/' || next.is_ascii_whitespace())
}

// The element ends at its own closing tag, past any of the same name opened inside it.
pub(super) fn closing(tag: &str, after: &str) -> Option<usize> {
    let name: String = tag[1..]
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    if name.is_empty() || tag.ends_with("/>") {
        return None;
    }
    let mut inside = 0usize;
    let mut at = 0;
    while let Some(open) = after[at..].find('<') {
        let start = at + open;
        let end = start + after[start..].find('>')? + 1;
        let rest = &after[start + 1..];
        if let Some(shut) = rest.strip_prefix('/') {
            if named(shut, &name) {
                if inside == 0 {
                    return Some(end);
                }
                inside -= 1;
            }
        } else if named(rest, &name) && !after[start..end].ends_with("/>") {
            inside += 1;
        }
        at = end;
    }
    None
}

// Word and the web end a sheet with a style on an element; the language ends it with a rule.
fn broken(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        let Some(shut) = rest[open..].find('>').map(|at| open + at + 1) else {
            break;
        };
        let tag = &rest[open..shut];
        let flat = tag
            .to_ascii_lowercase()
            .replace([' ', '\t', '\n', '\r'], "");
        let turn = TURNS.iter().position(|one| flat.contains(one));
        out.push_str(&rest[..open]);
        match turn {
            Some(at) if at % 2 == 0 => {
                out.push_str("<hr>");
                out.push_str(tag);
                rest = &rest[shut..];
            }
            Some(_) => {
                let ends = closing(tag, &rest[shut..]).map_or(shut, |at| shut + at);
                out.push_str(&rest[open..ends]);
                out.push_str("<hr>");
                rest = &rest[ends..];
            }
            None => {
                out.push_str(tag);
                rest = &rest[shut..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn attr(element: &Element, name: &str) -> Option<String> {
    element.node.attr(name).map(|one| one.to_string())
}

fn inner(handlers: &dyn Handlers, element: &Element) -> String {
    handlers.walk_children_content(element.node, element.context)
}

// Highlighted code paints its words with the same tags, and a mark inside code would change the code.
fn coded(node: &Node) -> bool {
    within(node, &["pre", "code"])
}

fn within(node: &Node, tags: &[&str]) -> bool {
    std::iter::successors(node.parent(), Node::parent)
        .any(|up| up.tag_name().is_some_and(|name| tags.contains(&name)))
}

// A space just inside a tag belongs to the sentence, not to the mark, or the words around it run together.
fn wrapped(raw: &str, open: &str, close: &str) -> HandlerResult {
    let words = raw.trim();
    if words.is_empty() {
        return raw.to_string().into();
    }
    let lead = &raw[..raw.len() - raw.trim_start().len()];
    let trail = &raw[raw.trim_end().len()..];
    format!("{lead}{open}{words}{close}{trail}").into()
}

fn pen(raw: &str, hue: Option<&str>) -> HandlerResult {
    match hue {
        None | Some("yellow") => wrapped(raw, "==", "=="),
        Some(hue) => wrapped(raw, "==", &format!("=={{{hue}}}")),
    }
}

fn marked(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let words = inner(handlers, element);
    if coded(element.node) {
        return Some(words.into());
    }
    let hue = attr(element, "data-pen")
        .filter(|one| tisty_markdown::vocab::pen(one))
        .or_else(|| {
            styled(element, &["background-color", "background"]).and_then(|one| nearest(one, true))
        });
    Some(pen(&words, hue.as_deref()))
}

fn underlined(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let words = inner(handlers, element);
    Some(match coded(element.node) {
        true => words.into(),
        false => wrapped(&words, "++", "++"),
    })
}

// Pasted pages colour words with `style` or `<font color>`; the language has a pen of the nearest palette colour.
fn painted(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    if coded(element.node) {
        return handlers.fallback(element);
    }
    if spaced_apart(element.node) {
        return Some(" ".into());
    }
    let style = attr(element, "style")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .replace(' ', "");
    let heavy = [
        "font-weight:700",
        "font-weight:bold",
        "font-weight:600",
        "font-weight:800",
    ]
    .iter()
    .any(|one| style.contains(one));
    let slanted = style.contains("font-style:italic");
    // A link's own colour is how a page shows it is a link, not a colour anyone chose for its words.
    let hue = match within(element.node, &["a"]) {
        true => None,
        false => styled(element, &["background-color", "background"])
            .and_then(|one| nearest(one, true))
            .or_else(|| {
                styled(element, &["color"])
                    .or_else(|| attr(element, "color").and_then(|one| rgb(&one)))
                    .and_then(|one| nearest(one, false))
            }),
    };
    if !heavy && !slanted && hue.is_none() {
        return handlers.fallback(element);
    }
    let mut out = inner(handlers, element);
    if slanted {
        out = wrapped(&out, "*", "*").content;
    }
    if heavy {
        out = wrapped(&out, "**", "**").content;
    }
    Some(match hue {
        Some(hue) => pen(&out, Some(&hue)),
        None => out.into(),
    })
}

// Chromium copies the space between two tags as a span holding one no-break space, styled like its words; it meant a plain space.
fn spaced_apart(node: &Node) -> bool {
    let mut children = kids(node);
    match (children.next(), children.next()) {
        (Some(only), None) => only.text().is_some_and(|said| &*said == "\u{a0}"),
        _ => false,
    }
}

// Google Docs wraps a whole copy in a bold tag that says it is not bold.
fn bolded(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let style = attr(element, "style").unwrap_or_default().replace(' ', "");
    if style.contains("font-weight:normal") || style.contains("font-weight:400") {
        return Some(inner(handlers, element).into());
    }
    handlers.fallback(element)
}

// A picture written into the page itself would put megabytes of letters in the text.
fn pictured(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    match attr(element, "src").is_some_and(|one| one.trim_start().starts_with("data:")) {
        true => Some(attr(element, "alt").unwrap_or_default().into()),
        false => handlers.fallback(element),
    }
}

fn folded(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let title = kids(element.node)
        .find(|one| one.tag_name() == Some("summary"))
        .map(|one| handlers.walk_children_content(&one, element.context))
        .unwrap_or_default();
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let body = inner(handlers, element);
    let body = body.trim();
    Some(format!("\n\n:::details {title}\n\n{body}\n\n:::\n\n").into())
}

fn styled(element: &Element, names: &[&str]) -> Option<(u8, u8, u8)> {
    style_colour(&attr(element, "style")?, names)
}

/// The pen a tag written inside Markdown asks for, by its `style` or an old `color`, as a pasted page's would be.
pub(super) fn written_hue(style: &str, color: Option<&str>) -> Option<String> {
    style_colour(style, &["background-color", "background"])
        .and_then(|one| nearest(one, true))
        .or_else(|| {
            style_colour(style, &["color"])
                .or_else(|| color.and_then(rgb))
                .and_then(|one| nearest(one, false))
        })
}

fn style_colour(style: &str, names: &[&str]) -> Option<(u8, u8, u8)> {
    style.split(';').find_map(|one| {
        let (name, value) = one.split_once(':')?;
        names
            .contains(&name.trim().to_ascii_lowercase().as_str())
            .then(|| rgb(value).or_else(|| value.split_whitespace().find_map(rgb)))
            .flatten()
    })
}

fn rgb(said: &str) -> Option<(u8, u8, u8)> {
    let said = said.trim().trim_end_matches(';').to_ascii_lowercase();
    if let Some(hex) = said.strip_prefix('#') {
        let wide = |at: usize, len: usize| u8::from_str_radix(hex.get(at..at + len)?, 16).ok();
        return match hex.len() {
            3 | 4 => Some((wide(0, 1)? * 17, wide(1, 1)? * 17, wide(2, 1)? * 17)),
            6 | 8 => Some((wide(0, 2)?, wide(2, 2)?, wide(4, 2)?)),
            _ => None,
        };
    }
    if let Some(inside) = said
        .strip_prefix("rgba(")
        .or_else(|| said.strip_prefix("rgb("))
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts: Vec<&str> = inside
            .split([',', ' ', '/'])
            .filter(|one| !one.is_empty())
            .collect();
        let channel = |one: &str| match one.strip_suffix('%') {
            Some(share) => share.parse::<f32>().ok().map(|n| n * 2.55),
            None => one.parse::<f32>().ok(),
        };
        let gone = parts
            .get(3)
            .and_then(|one| channel(one))
            .is_some_and(|alpha| alpha == 0.0);
        if gone || parts.len() < 3 {
            return None;
        }
        let at = |n: usize| channel(parts[n]).map(|one| one.clamp(0.0, 255.0) as u8);
        return Some((at(0)?, at(1)?, at(2)?));
    }
    NAMED
        .iter()
        .find(|(name, _)| *name == said)
        .map(|(_, one)| *one)
}

const NAMED: [(&str, (u8, u8, u8)); 12] = [
    ("red", (255, 0, 0)),
    ("orange", (255, 165, 0)),
    ("yellow", (255, 255, 0)),
    ("gold", (255, 215, 0)),
    ("green", (0, 128, 0)),
    ("lime", (0, 255, 0)),
    ("teal", (0, 128, 128)),
    ("blue", (0, 0, 255)),
    ("navy", (0, 0, 128)),
    ("purple", (128, 0, 128)),
    ("pink", (255, 192, 203)),
    ("brown", (165, 42, 42)),
];

// Each pen by the hue a person would call it; pale and deep shades of one colour share its hue.
const PALETTE: [(&str, f32); 10] = [
    ("red", 0.0),
    ("orange", 25.0),
    ("amber", 38.0),
    ("yellow", 52.0),
    ("green", 142.0),
    ("teal", 173.0),
    ("blue", 217.0),
    ("indigo", 239.0),
    ("purple", 271.0),
    ("pink", 330.0),
];

// Black, white and greys are how text is set, not a colour anyone chose to mark it with.
fn nearest((r, g, b): (u8, u8, u8), lit: bool) -> Option<String> {
    let most = r.max(g).max(b) as i32;
    let least = r.min(g).min(b) as i32;
    if most - least < if lit { 24 } else { 48 } || (lit && least > 245) {
        return None;
    }
    let hue = hue_of(r, g, b);
    let light = (most + least) as f32 / 510.0;
    if (12.0..48.0).contains(&hue) && light < 0.32 {
        return Some("brown".to_string());
    }
    PALETTE
        .iter()
        .min_by(|(_, a), (_, b)| apart(hue, *a).total_cmp(&apart(hue, *b)))
        .map(|(name, _)| name.to_string())
}

fn apart(one: f32, other: f32) -> f32 {
    let gap = (one - other).abs() % 360.0;
    gap.min(360.0 - gap)
}

fn hue_of(r: u8, g: u8, b: u8) -> f32 {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let most = r.max(g).max(b);
    let span = most - r.min(g).min(b);
    let raw = if most == r {
        ((g - b) / span).rem_euclid(6.0)
    } else if most == g {
        (b - r) / span + 2.0
    } else {
        (r - g) / span + 4.0
    };
    raw * 60.0
}
