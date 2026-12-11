use super::*;

fn card(target: &str) -> Link {
    Link {
        target: target.into(),
        card: true,
    }
}

fn mention(target: &str) -> Link {
    Link {
        target: target.into(),
        card: false,
    }
}

#[test]
fn a_card_and_a_mention_are_told_apart() {
    let body = "![Trips](tisty:doc/a-0001)\n\nSee [the bank](tisty:task/01ABC) today.";

    assert_eq!(
        links(body),
        vec![card("tisty:doc/a-0001"), mention("tisty:task/01ABC")]
    );
}

#[test]
fn a_link_inside_code_is_an_example() {
    let body =
        "```\n![Trips](tisty:doc/a-0001)\n```\n\n`[x](tisty:doc/a-0002)` and [y](tisty:doc/a-0003)";

    assert_eq!(links(body), vec![mention("tisty:doc/a-0003")]);
}

#[test]
fn a_name_in_double_brackets_is_no_link() {
    assert!(links("Read [[Trips]] first.").is_empty());
}

#[test]
fn the_same_link_twice_is_kept_once() {
    let body = "[a](tisty:doc/a-0001) and [b](tisty:doc/a-0001)";

    assert_eq!(links(body), vec![mention("tisty:doc/a-0001")]);
}

#[test]
fn each_link_is_told_with_where_it_starts_each_time_it_is_written() {
    let body = "# Trips

[a](tisty:doc/a-0001)
```
[x](tisty:doc/a-0002)
```
![b](tisty:doc/a-0001) and [[Bank]]";

    assert_eq!(
        link_spots(body),
        vec![
            (mention("tisty:doc/a-0001"), body.find("[a]").unwrap()),
            (card("tisty:doc/a-0001"), body.find("[b]").unwrap())
        ]
    );
}

#[test]
fn a_link_to_a_document_is_told_apart_from_the_heading_it_lands_on() {
    assert_eq!(doc_aimed("tisty:doc/a-0001"), Some(("a-0001", None)));
    assert_eq!(
        doc_aimed("tisty:doc/a-0001#the-vet"),
        Some(("a-0001", Some("the-vet")))
    );
    assert_eq!(doc_aimed("tisty:doc/a-0001#"), Some(("a-0001", None)));
    assert_eq!(doc_aimed("tisty:task/01ABC"), None);
}

#[test]
fn a_picture_comes_with_the_words_in_its_brackets() {
    let body = "![Rina on her chair](rina-3f9a1c2b.jpg)\n\n![](vet-9d02e4b7.png) and \
                [a link](x-0001.png)\n\n```\n![in code](code-1a2b3c4d.png)\n```";

    assert_eq!(
        pictures(body),
        vec![
            (
                "rina-3f9a1c2b.jpg".to_string(),
                "Rina on her chair".to_string()
            ),
            ("vet-9d02e4b7.png".to_string(), String::new()),
        ]
    );
}

#[test]
fn a_whole_address_is_read_for_its_kind_and_id() {
    for said in [
        "tisty://doc?id=4nnctnme-0220",
        "tisty://doc/trabajo/plan-semanal?id=4nnctnme-0220",
        "TISTY://DOC/x?id=4nnctnme-0220",
    ] {
        assert_eq!(addressed(said), Some((false, "4nnctnme-0220")), "{said}");
    }
    let task = "01M7NC27JDW2R8VEASK8NYP628";
    assert_eq!(
        addressed(&format!("tisty://task?id={task}")),
        Some((true, task))
    );
    assert_eq!(
        addressed(&format!("tisty://task/a/b?id={task}")),
        Some((true, task))
    );
}

#[test]
fn an_address_with_anything_else_in_it_is_no_address() {
    for said in [
        "tisty://doc?id=4nnctnme-0220#top",
        "tisty://doc?id=4nnctnme-0220&x=1",
        "tisty://doc?a?id=4nnctnme-0220",
        "tisty://doc/a?b?id=4nnctnme-0220",
        "tisty://doc/a#b?id=4nnctnme-0220",
        "tisty://doc?id=",
        "tisty://docs?id=4nnctnme-0220",
        "https://x.com/doc?id=4nnctnme-0220",
        "tisty:doc/4nnctnme-0220",
        "tisty://doc?id=4nnctnme-0220 ",
    ] {
        assert_eq!(addressed(said), None, "{said}");
    }
}

#[test]
fn the_target_of_a_link_is_found_without_its_brackets_or_title() {
    for (text, target) in [
        ("[a](t)", "t"),
        ("[a](<t>)", "t"),
        ("[a]( t \"title\")", "t"),
        ("x [a](tisty:doc/b-0001) y", "tisty:doc/b-0001"),
    ] {
        let at = text.find('[').unwrap();
        let aim = aimed_at(text, at).unwrap();
        assert_eq!(&text[aim], target, "{text}");
    }
}

#[test]
fn the_target_is_found_and_not_the_label_when_both_are_the_address() {
    let text = "[tisty://doc?id=4nnctnme-0220](tisty://doc?id=4nnctnme-0220)";

    let aim = aimed_at(text, 0).unwrap();

    assert_eq!(aim.start, text.find("](").unwrap() + 2);
    assert_eq!(&text[aim], "tisty://doc?id=4nnctnme-0220");
}

#[test]
fn no_target_is_found_where_no_link_opens() {
    assert_eq!(aimed_at("[a] (t)", 0), None);
    assert_eq!(aimed_at("a [b](c)", 0), None);
    assert_eq!(aimed_at("[a](t", 0), None);
}
