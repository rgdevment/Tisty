//! Which block of a document is the one a window has, once its words changed: the wrong one would be written over.

use tisty_markdown::diagrams::{self, Diagram, Place, Seek};

fn said(one: &Diagram) -> String {
    diagrams::as_read(&one.source)
}

fn beside(all: &[Diagram], at: Option<usize>) -> Option<String> {
    at.and_then(|at| all.get(at)).map(said)
}

fn neighbours(all: &[Diagram], at: usize) -> [Option<String>; 2] {
    [beside(all, at.checked_sub(1)), beside(all, Some(at + 1))]
}

fn how_many(all: &[Diagram], words: &str) -> usize {
    all.iter().filter(|one| said(one) == words).count()
}

fn is_wall(line: &str) -> bool {
    line.starts_with("```") || line.starts_with("~~~")
}

// The nearest line that says something: one that only opens or closes a fence looks like any other.
fn close_to<'a>(lines: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    lines
        .map(str::trim)
        .find(|line| !line.is_empty() && !is_wall(line))
}

fn above<'a>(text: &'a str, one: &Diagram) -> Option<&'a str> {
    close_to(text[..one.at.start].lines().rev())
}

fn below<'a>(text: &'a str, one: &Diagram) -> Option<&'a str> {
    close_to(text[one.at.end..].lines())
}

fn is_by_the_same_text(knew: &str, mine: &Diagram, text: &str, one: &Diagram) -> bool {
    above(text, one) == above(knew, mine) || below(text, one) == below(knew, mine)
}

/// Of several blocks that said the same one is missing, and the one left at the place may not be the window's.
pub fn is_doubtful(knew: &str, place: Place, text: &str, seek: Seek, was: &str) -> bool {
    let (had, has) = (
        diagrams::sought_in(knew, seek),
        diagrams::sought_in(text, seek),
    );
    let words = diagrams::as_read(was);
    let before = how_many(&had, &words);
    if before < 2 || how_many(&has, &words) >= before {
        return false;
    }
    let stands = had
        .iter()
        .find(|one| one.at.start == place.at)
        .zip(has.get(place.nth).filter(|one| said(one) == words))
        .is_some_and(|(mine, one)| is_by_the_same_text(knew, mine, text, one));
    has.len() < had.len() || !stands
}

/// The block with other words now, only where nothing else could be it: between the same two blocks, by the same
/// text, and saying what the document did not say before or what the window already knew it said. Where it stood is not enough, since the one after a block
/// that was taken out stands there too.
pub fn known_again(
    knew: &str,
    place: Place,
    text: &str,
    seek: Seek,
    was: &str,
) -> Option<(Place, String)> {
    let (had, has) = (
        diagrams::sought_in(knew, seek),
        diagrams::sought_in(text, seek),
    );
    if how_many(&has, &diagrams::as_read(was)) > 0 {
        return None;
    }
    let mine = had.iter().position(|one| one.at.start == place.at)?;
    let around = neighbours(&had, mine);
    let is_mine = |at: usize| {
        let (one, words) = (&has[at], said(&has[at]));
        let (now, then) = (how_many(&has, &words), how_many(&had, &words));
        let is_known = words == said(&had[mine]) && now == then;
        neighbours(&has, at) == around
            && (now > then || is_known)
            && is_by_the_same_text(knew, &had[mine], text, one)
    };
    let mut fits = (0..has.len()).filter(|&at| is_mine(at));
    let nth = fits.next()?;
    if fits.next().is_some() {
        return None;
    }
    let at = has[nth].at.start;
    Some((Place { at, nth }, has[nth].source.clone()))
}

#[cfg(test)]
#[path = "known_block_test.rs"]
mod tests;
