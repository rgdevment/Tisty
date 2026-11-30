use super::{doc_asked, doc_linked, linked, of_doc, of_placed, of_task};
use crate::State;
use crate::model::{Folder, Kept};
use ulid::Ulid;

const ID: &str = "4nnctnme-0039";

fn folder(state: &mut State, name: &str, parent: Option<Ulid>) -> Ulid {
    let id = Ulid::generate();
    let mut one = Folder::new(id, name, name);
    one.parent = parent;
    state.folders.insert(id, one);
    id
}

fn kept(
    state: &mut State,
    file: &str,
    title: Option<&str>,
    folder: Option<Ulid>,
    page_of: Option<Ulid>,
) -> Ulid {
    let id = Ulid::generate();
    let one: Kept = serde_json::from_value(serde_json::json!({
        "id": id.to_string(), "file": file, "order": file, "title": title,
        "folder": folder.map(|at| at.to_string()),
        "page_of": page_of.map(|of| of.to_string()),
    }))
    .unwrap();
    state.docs.insert(id, one);
    id
}

fn address(state: &State, id: Ulid) -> String {
    of_doc(state, &state.docs[&id])
}

#[test]
fn an_address_says_where_the_document_sits_and_ends_in_its_id() {
    let mut state = State::default();
    let personal = folder(&mut state, "Personal", None);
    let projects = folder(&mut state, "Proyectos", Some(personal));
    let doc = kept(
        &mut state,
        ID,
        Some("Validación de datos"),
        Some(projects),
        None,
    );

    let said = address(&state, doc);

    assert_eq!(
        said,
        "tisty://doc/personal/proyectos/validacion-de-datos?id=4nnctnme-0039"
    );
    assert_eq!(doc_asked(&said), Some(ID));
}

#[test]
fn a_page_is_named_after_its_book_and_the_folder_the_book_sits_in() {
    let mut state = State::default();
    let work = folder(&mut state, "Trabajo", None);
    let book = kept(&mut state, "4nnctnme-0001", Some("Actas"), Some(work), None);
    let page = kept(&mut state, ID, Some("Marzo"), None, Some(book));

    assert_eq!(
        address(&state, page),
        "tisty://doc/trabajo/actas/marzo?id=4nnctnme-0039"
    );
}

#[test]
fn a_name_keeps_only_what_any_keyboard_types() {
    let mut state = State::default();
    let odd = folder(&mut state, "¿Qué?  —  C++ & más…", None);
    let doc = kept(
        &mut state,
        ID,
        Some("  Año 2026: señales  "),
        Some(odd),
        None,
    );

    assert_eq!(
        address(&state, doc),
        "tisty://doc/que-c-mas/ano-2026-senales?id=4nnctnme-0039"
    );
}

#[test]
fn a_document_with_no_name_to_spell_is_its_id_alone() {
    let mut state = State::default();
    let untitled = kept(&mut state, ID, None, None, None);
    let unspelled = kept(&mut state, "4nnctnme-0040", Some("日本語"), None, None);

    assert_eq!(address(&state, untitled), "tisty://doc?id=4nnctnme-0039");
    assert_eq!(address(&state, unspelled), "tisty://doc?id=4nnctnme-0040");
}

#[test]
fn a_long_title_is_cut_short_and_never_ends_in_a_dash() {
    let mut state = State::default();
    let title = format!("{} y lo que sigue", "palabra ".repeat(6).trim_end());
    let doc = kept(&mut state, ID, Some(&title), None, None);

    let said = address(&state, doc);
    let name = said
        .strip_prefix("tisty://doc/")
        .and_then(|rest| rest.strip_suffix("?id=4nnctnme-0039"))
        .unwrap();

    assert_eq!(name, "palabra-palabra-palabra-palabra-palabra-palabra");
    assert_eq!(doc_asked(&said), Some(ID));
}

#[test]
fn the_id_opens_the_document_whatever_the_names_say() {
    for said in [
        "tisty://doc?id=4nnctnme-0039",
        "tisty://doc/?id=4nnctnme-0039",
        "tisty://doc/renamed/and/moved/since?id=4nnctnme-0039",
        "TISTY://DOC/Personal?id=4nnctnme-0039",
        "  tisty://doc/personal?id=4nnctnme-0039\n",
    ] {
        assert_eq!(doc_asked(said), Some(ID), "{said}");
    }
}

#[test]
fn an_address_carries_nothing_but_the_id_of_a_document() {
    for said in [
        "",
        ID,
        "tisty://doc",
        "tisty://doc/personal/proyectos",
        "tisty://doc?id=",
        "tisty://doc?id=validacion de datos",
        "tisty://doc?id=../../secrets",
        "tisty://doc?id=4nnctnme-0039&folder=personal",
        "tisty://doc?folder=personal&id=4nnctnme-0039",
        "tisty://doc/a?id=4nnctnme-0039#more",
        "tisty://doc/a#b?id=4nnctnme-0039",
        "tisty://doc/a?b?id=4nnctnme-0039",
        "tisty://doc?id=4nnctnme-0039%20",
        "tisty://docs?id=4nnctnme-0039",
        "tisty://task?id=4nnctnme-0039",
        "tisty://open?path=4nnctnme-0039",
        "https://doc?id=4nnctnme-0039",
        "日本語のアドレス?id=4nnctnme-0039",
    ] {
        assert_eq!(doc_asked(said), None, "{said}");
    }
}

#[test]
fn a_link_with_the_id_yields_it_whatever_the_case_of_the_scheme_or_the_anchor() {
    assert_eq!(doc_linked(&format!("tisty:doc/{ID}")), Some(ID));
    assert_eq!(doc_linked(&format!("TISTY:DOC/{ID}#hotels")), Some(ID));
    assert_eq!(doc_linked(&format!("  tisty:doc/{ID}  ")), Some(ID));
}

#[test]
fn a_link_with_a_bad_id_or_another_shape_yields_nothing() {
    assert_eq!(doc_linked("tisty:doc/"), None);
    assert_eq!(doc_linked("tisty:doc/not-an-id"), None);
    assert_eq!(doc_linked("tisty:doc/#hotels"), None);
    assert_eq!(doc_linked(ID), None);
    assert_eq!(doc_linked(&format!("tisty://doc/hotels?id={ID}")), None);
    assert_eq!(doc_linked(&format!("tisty://doc?id={ID}")), None);
    assert_eq!(doc_linked("tis"), None);
}

#[test]
fn a_placed_address_names_the_folders_and_the_title_and_round_trips_to_its_id() {
    let mut state = State::default();
    let personal = folder(&mut state, "Personal", None);
    let projects = folder(&mut state, "Proyectos", Some(personal));

    let said = of_placed(&state, Some(projects), None, Some("Validación"), ID);

    assert_eq!(
        said,
        "tisty://doc/personal/proyectos/validacion?id=4nnctnme-0039"
    );
    assert_eq!(doc_asked(&said), Some(ID));
}

#[test]
fn a_placed_page_of_a_book_starts_with_the_folder_and_title_of_the_book() {
    let mut state = State::default();
    let work = folder(&mut state, "Trabajo", None);
    let other = folder(&mut state, "Otra", None);
    let book = kept(&mut state, "4nnctnme-0001", Some("Actas"), Some(work), None);

    let said = of_placed(&state, Some(other), Some(book), Some("Marzo"), ID);

    assert_eq!(said, "tisty://doc/trabajo/actas/marzo?id=4nnctnme-0039");
    assert_eq!(doc_asked(&said), Some(ID));
}

#[test]
fn a_placed_address_with_no_folder_and_no_book_is_just_the_title() {
    let state = State::default();

    let said = of_placed(&state, None, None, Some("Suelto"), ID);

    assert_eq!(said, "tisty://doc/suelto?id=4nnctnme-0039");
    assert_eq!(doc_asked(&said), Some(ID));
}

#[test]
fn a_placed_address_with_no_title_and_no_place_is_the_id_alone() {
    let state = State::default();

    let said = of_placed(&state, None, None, None, ID);

    assert_eq!(said, "tisty://doc?id=4nnctnme-0039");
    assert_eq!(doc_asked(&said), Some(ID));
}

#[test]
fn the_address_of_a_kept_document_equals_the_placed_one() {
    let mut state = State::default();
    let work = folder(&mut state, "Trabajo", None);
    let book = kept(&mut state, "4nnctnme-0001", Some("Actas"), Some(work), None);
    let page = kept(&mut state, ID, Some("Marzo"), None, Some(book));
    let shelved = kept(&mut state, "4nnctnme-0002", Some("Plan"), Some(work), None);

    for id in [page, shelved, book] {
        let one = &state.docs[&id];
        assert_eq!(
            of_doc(&state, one),
            of_placed(
                &state,
                one.folder,
                one.page_of,
                one.title.as_deref(),
                &one.file
            )
        );
    }
}

#[test]
fn the_address_of_a_task_carries_its_id_and_is_no_document() {
    let said = of_task("01KABCDEFGHJKMNPQRSTVWXYZ0");

    assert_eq!(said, "tisty://task?id=01KABCDEFGHJKMNPQRSTVWXYZ0");
    assert_eq!(doc_asked(&said), None);
}

#[test]
fn a_link_wraps_the_title_around_the_address() {
    assert_eq!(
        linked("Plan", "tisty://doc/plan?id=4nnctnme-0039"),
        "[Plan](tisty://doc/plan?id=4nnctnme-0039)"
    );
}

#[test]
fn a_link_escapes_brackets_and_backslashes_in_the_title_and_trims_it() {
    assert_eq!(
        linked("  a [b] c\\d  ", "tisty://task?id=X"),
        "[a \\[b\\] c\\\\d](tisty://task?id=X)"
    );
}

#[test]
fn a_linked_address_still_gives_back_its_id() {
    let mut state = State::default();
    let work = folder(&mut state, "Trabajo", None);
    let doc = kept(&mut state, ID, Some("Notas [1]"), Some(work), None);
    let said = of_doc(&state, &state.docs[&doc]);

    let link = linked("Notas [1]", &said);
    let inside = link
        .strip_suffix(')')
        .and_then(|rest| rest.split_once("](").map(|(_, address)| address))
        .unwrap();

    assert_eq!(doc_asked(inside), Some(ID));
}
