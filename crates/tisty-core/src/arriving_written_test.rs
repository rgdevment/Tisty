use std::ops::Range;

fn read_as_maths(text: &str) -> Vec<Range<usize>> {
    fn walk(blocks: &[tisty_markdown::Block], out: &mut Vec<Range<usize>>) {
        for one in blocks {
            out.extend(
                one.spans
                    .iter()
                    .filter(|span| span.mark == tisty_markdown::Mark::Math)
                    .map(|span| span.at.clone()),
            );
            walk(&one.inner, out);
        }
    }
    let mut out = Vec::new();
    walk(tisty_markdown::read(text).blocks(), &mut out);
    out
}

const LINES: [&str; 30] = [
    "$a<b>c</b>$",
    "$$x<sup>2</sup>$$",
    "precio $5 y $6",
    "$a $b$",
    "a$b$c",
    "$ a$",
    "$a $",
    "$5$",
    "x $a$1",
    "\\$a$",
    "$a\\$b$",
    "$a$$b$",
    "$$a$ b$$",
    "{$a}$",
    "$a$ y $b$",
    "$$a$$b",
    "$a$b$c$",
    "($a$)",
    "$a<b>$",
    "$x<div>y</div>$ z",
    "precio $5, total $10 y <b>x</b>",
    "a $b`c$` d",
    "$a` b$ `c",
    "$a$$",
    "$$a$",
    "x$$a$$y",
    "$\\$$",
    "$a$-b",
    "$1+1$",
    "US$5 o $a$",
];

#[test]
fn a_formula_is_never_read_wider_than_the_reader_reads_maths() {
    // Only a build whose reader knows maths can say; without it there is nothing to hold up against.
    if read_as_maths("$x$").is_empty() {
        return;
    }
    for line in LINES {
        let read: Vec<&str> = read_as_maths(line)
            .into_iter()
            .map(|at| &line[at])
            .collect();
        for at in super::formulas(line) {
            assert!(
                read.contains(&&line[at.clone()]),
                "{line:?}: {:?} is not maths to the reader {read:?}",
                &line[at]
            );
        }
    }
}

#[test]
fn a_formula_ends_at_the_next_run_of_dollars_and_pairs_its_braces() {
    let found = |line: &str| -> Vec<String> {
        super::formulas(line)
            .into_iter()
            .map(|at| line[at].to_string())
            .collect()
    };
    assert_eq!(found("$a $b$"), ["$b$"]);
    assert_eq!(found("US$5 o $a$"), ["$a$"]);
    assert!(found("$a$$b$").is_empty());
    assert!(found("{$a}$").is_empty());
    assert_eq!(found("$a$ y $$b$$"), ["$a$", "$$b$$"]);
}

#[test]
fn a_display_block_is_never_read_wider_than_the_reader_reads_maths() {
    if read_as_maths("$x$").is_empty() {
        return;
    }
    for body in [
        "$$\na<b>c</b>\n$$\n",
        "$$\na $$ <b>x</b>\n$$\n",
        "Antes\n$$\nx\n$$\ndespues\n",
        "- uno\n  $$\n  x\n  $$\n",
    ] {
        let read = read_as_maths(body);
        let mut at = 0;
        for (line, marked) in body.split_inclusive('\n').zip(super::displayed(body)) {
            let within = at..at + line.trim_end().len();
            assert!(
                !marked
                    || read
                        .iter()
                        .any(|one| one.start <= within.start && within.end <= one.end),
                "{body:?}: {line:?} is not maths to the reader"
            );
            at += line.len();
        }
    }
}
