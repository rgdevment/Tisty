use super::*;

fn file(room: &Room, said: &str) -> Target {
    let target = gemini(room);
    std::fs::create_dir_all(target.at.parent().unwrap()).unwrap();
    std::fs::write(&target.at, said).unwrap();
    target
}

#[test]
fn a_line_inside_a_code_block_does_not_count_as_present() {
    let room = room();
    for fence in ["```", "~~~", "```md", "  ```"] {
        let target = file(&room, &format!("- tea\n{fence}\n@shared-a.md\n{fence}\n"));
        assert!(lacks(&target, "@shared-a.md"), "{fence}");
    }
}

#[test]
fn a_line_outside_the_code_block_counts_as_present() {
    let room = room();
    let target = file(&room, "```\n@a.md\n```\n@shared-a.md\n");
    assert!(!lacks(&target, "@shared-a.md"));
    assert!(lacks(&target, "@a.md"));
}

#[test]
fn the_line_is_added_outside_the_block_when_only_a_fenced_copy_is_there() {
    let room = room();
    let target = file(&room, "```\n@shared-a.md\n```\n");
    assert_eq!(
        lead_in(room.data.path(), &room.ledger, &target, "@shared-a.md"),
        Ok(true)
    );
    assert_eq!(read(&target), "```\n@shared-a.md\n```\n@shared-a.md\n");
    assert!(!lacks(&target, "@shared-a.md"));
    assert_eq!(
        lead_in(room.data.path(), &room.ledger, &target, "@shared-a.md"),
        Ok(false)
    );
}

#[test]
fn taking_the_line_out_leaves_the_one_inside_a_code_block() {
    let room = room();
    let target = file(
        &room,
        "@shared-a.md\n~~~\n@shared-a.md\n~~~\n@shared-a.md\n- tea\n",
    );
    assert_eq!(
        lead_out(room.data.path(), &room.ledger, &target, "@shared-a.md"),
        Ok(true)
    );
    assert_eq!(read(&target), "~~~\n@shared-a.md\n~~~\n- tea\n");
}

#[test]
fn a_file_with_the_line_only_in_a_block_has_nothing_to_take_out() {
    let room = room();
    let target = file(&room, "```\n@shared-a.md\n```\n");
    assert_eq!(
        lead_out(room.data.path(), &room.ledger, &target, "@shared-a.md"),
        Ok(false)
    );
    assert_eq!(read(&target), "```\n@shared-a.md\n```\n");
}

#[test]
fn only_the_line_asked_for_leaves_and_the_others_stay() {
    let room = room();
    let target = file(
        &room,
        "- tea\n@tisty-rules.md\n@shared-a.md\n@shared-b.md\n",
    );
    assert_eq!(
        lead_out(room.data.path(), &room.ledger, &target, "@shared-a.md"),
        Ok(true)
    );
    assert_eq!(read(&target), "- tea\n@tisty-rules.md\n@shared-b.md\n");
    assert!(lacks(&target, "@shared-a.md"));
    assert!(!lacks(&target, "@shared-b.md"));
    assert!(!lacks(&target, "@tisty-rules.md"));
}

#[test]
fn several_lines_are_added_one_each_and_the_old_one_stays() {
    let room = room();
    let target = file(&room, "- tea\n@tisty-rules.md\n");
    for line in ["@shared-a.md", "@shared-b.md"] {
        assert_eq!(
            lead_in(room.data.path(), &room.ledger, &target, line),
            Ok(true)
        );
    }
    assert_eq!(
        read(&target),
        "- tea\n@tisty-rules.md\n@shared-a.md\n@shared-b.md\n"
    );
}
