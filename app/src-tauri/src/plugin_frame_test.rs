use super::*;

fn ask_at(home: &str, method: Method, path: &str) -> Request<Vec<u8>> {
    Request::builder()
        .method(method)
        .uri(format!("{home}{path}"))
        .body(Vec::new())
        .unwrap()
}

fn ask(method: Method, path: &str) -> Request<Vec<u8>> {
    let id = path.split('/').nth(1).unwrap_or_default();
    ask_at(&origin_at(id), method, path)
}

fn status_at(live: &Live, home: &str, path: &str) -> StatusCode {
    serve(live, &Shelf::EMPTY, &ask_at(home, Method::GET, path)).status()
}

fn mine(id: &str) -> String {
    policy(&origin_at(id), id)
}

fn get(live: &Live, path: &str) -> Response<Vec<u8>> {
    serve(live, &Shelf::EMPTY, &ask(Method::GET, path))
}

fn package() -> (tempfile::TempDir, Live) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<p>hi</p>").unwrap();
    std::fs::write(dir.path().join("app.js"), "1").unwrap();
    std::fs::write(dir.path().join(".hidden"), "x").unwrap();
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    std::fs::write(dir.path().join("sub").join("a.css"), "b{}").unwrap();
    let live = Live::default();
    assert!(live.open("demo", dir.path().to_path_buf()));
    (dir, live)
}

#[test]
fn an_id_with_two_dashes_in_a_row_is_refused() {
    assert!(!id_well_formed("a--b"));
}

#[test]
fn malformed_ids_are_refused_by_the_check_and_by_open() {
    let long = "a".repeat(41);
    let live = Live::default();
    for id in [
        "ab",
        "A-b",
        "a-",
        "a--b",
        "1ab",
        long.as_str(),
        "",
        "a_b",
        "abé",
    ] {
        assert!(!id_well_formed(id), "{id}");
        assert!(!live.open(id, PathBuf::from(".")), "{id}");
    }
    assert!(id_well_formed("abc"));
    assert!(id_well_formed("a-b1"));
    assert!(id_well_formed(&"a".repeat(40)));
}

#[test]
fn a_plugin_nobody_opened_is_not_found() {
    let live = Live::default();
    assert_eq!(
        get(&live, "/demo/index.html").status(),
        StatusCode::NOT_FOUND
    );
}

#[test]
fn a_plugin_that_was_closed_is_not_found_again() {
    let (_dir, live) = package();
    assert_eq!(get(&live, "/demo/app.js").status(), StatusCode::OK);
    live.close("demo");
    assert_eq!(get(&live, "/demo/app.js").status(), StatusCode::NOT_FOUND);
}

#[test]
fn a_served_file_carries_its_type_and_the_isolation_headers() {
    let (_dir, live) = package();
    let reply = get(&live, "/demo/app.js");
    assert_eq!(reply.status(), StatusCode::OK);
    assert_eq!(reply.body(), b"1");
    let header = |name: &str| {
        reply
            .headers()
            .get(name)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(header("Content-Type"), "text/javascript; charset=utf-8");
    assert_eq!(header("Content-Security-Policy"), mine("demo"));
    assert_eq!(header("Access-Control-Allow-Origin"), "*");
    assert_eq!(header("X-Content-Type-Options"), "nosniff");
    assert_eq!(header("Referrer-Policy"), "no-referrer");
}

#[test]
fn an_empty_file_path_serves_the_index_page() {
    let (_dir, live) = package();
    let reply = get(&live, "/demo/");
    assert_eq!(reply.status(), StatusCode::OK);
    assert_eq!(reply.body(), b"<p>hi</p>");
    assert_eq!(
        reply.headers().get("Content-Type").unwrap(),
        "text/html; charset=utf-8"
    );
}

#[test]
fn a_plugin_named_without_its_closing_slash_is_not_found() {
    let (_dir, live) = package();
    assert_eq!(get(&live, "/demo").status(), StatusCode::NOT_FOUND);
}

#[test]
fn a_file_in_a_subfolder_is_served() {
    let (_dir, live) = package();
    let reply = get(&live, "/demo/sub/a.css");
    assert_eq!(reply.status(), StatusCode::OK);
    assert_eq!(
        reply.headers().get("Content-Type").unwrap(),
        "text/css; charset=utf-8"
    );
}

#[test]
fn anything_but_a_get_is_not_allowed() {
    let (_dir, live) = package();
    for method in [
        Method::POST,
        Method::PUT,
        Method::DELETE,
        Method::HEAD,
        Method::OPTIONS,
    ] {
        let reply = serve(&live, &Shelf::EMPTY, &ask(method.clone(), "/demo/app.js"));
        assert_eq!(reply.status(), StatusCode::METHOD_NOT_ALLOWED, "{method}");
        assert!(reply.body().is_empty());
    }
}

#[test]
fn paths_that_could_leave_the_package_or_hide_in_it_are_not_found() {
    let (_dir, live) = package();
    for path in [
        "/demo/../app.js",
        "/demo/sub/../app.js",
        "/demo/.hidden",
        "/demo/sub/.x",
        "/demo/%2e%2e/app.js",
        "/demo/%2E%2E/app.js",
        "/demo/a%2fb",
        "/demo//app.js",
        "/demo/sub//a.css",
        "/demo/caf%C3%A9.js",
        "/demo/a%5Cb",
    ] {
        assert_eq!(get(&live, path).status(), StatusCode::NOT_FOUND, "{path}");
    }
}

#[test]
fn a_path_with_a_backslash_or_a_non_ascii_letter_has_no_inner_part() {
    for path in ["/demo/a\\b", "/demo/..\\x", "/demo/é.js", "/demo/a b"] {
        assert!(inner(path).is_none(), "{path}");
    }
    assert!(inner("demo/app.js").is_none());
    assert!(inner("/ab/app.js").is_none());
}

#[test]
fn a_path_over_the_longest_allowed_is_not_found() {
    let (_dir, live) = package();
    let name = "a".repeat(LONGEST_PATH);
    assert!(inner(&format!("/demo/{name}")).is_none());
    assert_eq!(
        get(&live, &format!("/demo/{name}")).status(),
        StatusCode::NOT_FOUND
    );
    let fits = format!("/demo/{}", "a".repeat(LONGEST_PATH - "/demo/".len()));
    assert_eq!(fits.len(), LONGEST_PATH);
    assert!(inner(&fits).is_some());
}

#[test]
fn a_folder_or_a_missing_file_is_not_found() {
    let (_dir, live) = package();
    assert_eq!(get(&live, "/demo/sub").status(), StatusCode::NOT_FOUND);
    assert_eq!(get(&live, "/demo/nope.js").status(), StatusCode::NOT_FOUND);
}

#[test]
fn a_plugin_cannot_read_the_package_of_another_plugin() {
    let (_dir, live) = package();
    let other = tempfile::tempdir().unwrap();
    std::fs::write(other.path().join("secret.txt"), "s").unwrap();
    assert!(live.open("other", other.path().to_path_buf()));
    assert_eq!(
        get(&live, "/demo/secret.txt").status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(get(&live, "/other/secret.txt").status(), StatusCode::OK);
}

// One of Tisty's own and one of the community's, each with the same files.
fn both_kinds() -> (tempfile::TempDir, Live) {
    let (dir, live) = package();
    let served = |together| Served {
        folder: dir.path().to_path_buf(),
        together,
        ..Served::default()
    };
    live.keep([
        ("official".to_owned(), served(true)),
        ("demo".to_owned(), served(false)),
        ("other".to_owned(), served(false)),
    ]);
    (dir, live)
}

fn each_has_its_place() -> bool {
    origin_at("demo") != origin()
}

#[test]
fn an_address_serves_the_files_of_its_own_plugin_alone() {
    let (_dir, live) = both_kinds();
    for id in ["official", "demo", "other"] {
        let file = format!("/{id}/app.js");
        assert_eq!(status_at(&live, &origin_at(id), &file), StatusCode::OK);
        if !each_has_its_place() {
            continue;
        }
        for place in ["official", "demo", "other", "nobody"] {
            let turned = format!("7.{place}");
            for at in [place, turned.as_str()] {
                let served = status_at(&live, &origin_at(at), &file) == StatusCode::OK;
                assert_eq!(served, place == id, "{file} at {at}");
            }
        }
    }
}

#[test]
fn only_tistys_own_plugins_are_served_at_the_address_they_share() {
    let (_dir, live) = both_kinds();
    assert_eq!(
        status_at(&live, &origin(), "/official/app.js"),
        StatusCode::OK
    );
    if each_has_its_place() {
        assert_eq!(
            status_at(&live, &origin(), "/demo/app.js"),
            StatusCode::NOT_FOUND
        );
    }
}

#[test]
fn a_place_that_only_resembles_a_plugins_serves_nothing() {
    if !each_has_its_place() {
        return;
    }
    let (_dir, live) = both_kinds();
    for place in [
        "x.demo",
        "7x.demo",
        "7.7.demo",
        "-7.demo",
        "demo.demo",
        "demo.7",
        "demox",
    ] {
        assert_eq!(
            status_at(&live, &origin_at(place), "/demo/app.js"),
            StatusCode::NOT_FOUND,
            "{place}"
        );
    }
    for home in [
        "http://tauri.localhost",
        "http://addons.localhost",
        "http://demo",
    ] {
        assert_eq!(
            status_at(&live, home, "/demo/app.js"),
            StatusCode::NOT_FOUND,
            "{home}"
        );
    }
}

#[test]
fn an_address_is_known_as_the_engine_hands_it_over_too() {
    let (_dir, live) = both_kinds();
    assert_eq!(
        status_at(&live, "tisty-plugin://localhost", "/official/app.js"),
        StatusCode::OK
    );
    if each_has_its_place() {
        let handed = "tisty-plugin://demo.addons.localhost";
        assert_eq!(status_at(&live, handed, "/demo/app.js"), StatusCode::OK);
        assert_eq!(
            status_at(&live, handed, "/official/app.js"),
            StatusCode::NOT_FOUND
        );
    }
}

#[test]
fn the_policy_names_the_address_a_page_was_asked_at() {
    let (_dir, live) = both_kinds();
    for home in [origin(), origin_at("official"), origin_at("7.official")] {
        let asked = ask_at(&home, Method::GET, "/official/app.js");
        let reply = serve(&live, &Shelf::EMPTY, &asked);
        assert_eq!(
            reply.headers().get("Content-Security-Policy").unwrap(),
            policy(&home, "official").as_str()
        );
    }
}

#[test]
fn the_policy_of_a_plugin_names_only_its_own_path_and_no_loose_source() {
    let mine = policy(&origin_at("demo"), "demo");
    let own = format!("{}/demo/", origin_at("demo"));
    assert!(mine.contains(&own));
    assert!(!mine.contains("/other/"));
    assert!(!policy(&origin_at("other"), "other").contains("/demo/"));
    assert!(!mine.contains("'self'"));
    assert!(!mine.contains("'unsafe-eval'"));
    assert!(mine.starts_with("default-src 'none'"));
    assert!(
        mine.ends_with("; webrtc 'block'; sandbox allow-scripts"),
        "a plugin page shown outside its frame would keep an origin of its own"
    );
    for part in mine.split(';') {
        assert!(
            !part.split_whitespace().any(|source| source == "*"),
            "{part}"
        );
    }
}

#[test]
fn a_link_inside_the_package_that_points_outside_is_not_followed() {
    let (dir, live) = package();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("secret.txt"), "s").unwrap();
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(dir.path().join("link"))
        .arg(outside.path())
        .output()
        .map(|done| done.status.success())
        .unwrap_or(false);
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(outside.path(), dir.path().join("link")).is_ok();
    assert!(made, "the test could not make a link inside the package");
    assert_eq!(
        get(&live, "/demo/link/secret.txt").status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(get(&live, "/demo/app.js").status(), StatusCode::OK);
}

#[test]
fn a_plugin_never_reads_a_file_outside_its_folder() {
    let (dir, _live) = package();
    let segments = vec!["..".to_string(), "x".to_string()];
    assert!(read_without_leaving(dir.path(), &segments).is_none());
    let parent = dir.path().parent().unwrap().to_path_buf();
    let escape = vec![
        "..".to_string(),
        parent.file_name().unwrap().to_string_lossy().into_owned(),
    ];
    assert!(read_without_leaving(dir.path(), &escape).is_none());
}

#[test]
fn keeping_the_open_plugins_serves_those_alone() {
    let (dir, live) = package();
    live.keep([
        (
            "other".to_owned(),
            Served {
                folder: dir.path().to_path_buf(),
                uses: Vec::new(),
                files: None,
                together: false,
            },
        ),
        (
            "Not-An-Id".to_owned(),
            Served {
                folder: dir.path().to_path_buf(),
                uses: Vec::new(),
                files: None,
                together: false,
            },
        ),
    ]);

    assert_eq!(get(&live, "/demo/app.js").status(), StatusCode::NOT_FOUND);
    assert_eq!(get(&live, "/other/app.js").status(), StatusCode::OK);
    assert_eq!(
        get(&live, "/Not-An-Id/app.js").status(),
        StatusCode::NOT_FOUND
    );
}

const LIBRARY_CODE: &[u8] = b"export default 1;";
const SHARED_TABLE: &[Library] = &[Library {
    named: "mermaid@11",
    table: "# mermaid 11.4.0
56332e0a55734bc2b73df56a2df8635ed5c5b24b6d7a456b41de7cab9a2f3814  mermaid.min.js
56332e0a55734bc2b73df56a2df8635ed5c5b24b6d7a456b41de7cab9a2f3814  style.css
",
    fence: None,
}];

// A plugin that declares the library, one that does not, and the folder holding the library's files.
fn declared() -> (tempfile::TempDir, tempfile::TempDir, Live) {
    let (plugin, live) = package();
    let shelf = tempfile::tempdir().unwrap();
    let folder = shelf.path().join("mermaid@11");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("mermaid.min.js"), LIBRARY_CODE).unwrap();
    std::fs::write(folder.join("style.css"), LIBRARY_CODE).unwrap();
    std::fs::write(folder.join("unlisted.js"), LIBRARY_CODE).unwrap();
    std::fs::write(shelf.path().join("secret.js"), LIBRARY_CODE).unwrap();
    live.keep([
        (
            "demo".to_owned(),
            Served {
                folder: plugin.path().to_path_buf(),
                uses: vec!["mermaid@11".to_owned()],
                files: None,
                together: false,
            },
        ),
        (
            "bare".to_owned(),
            Served {
                folder: plugin.path().to_path_buf(),
                uses: Vec::new(),
                files: None,
                together: false,
            },
        ),
    ]);
    (plugin, shelf, live)
}

fn through(live: &Live, root: &tempfile::TempDir, path: &str) -> Response<Vec<u8>> {
    let shelf = Shelf {
        read: &|at| std::fs::read(root.path().join(at)).ok(),
        shared: SHARED_TABLE,
    };
    serve(live, &shelf, &ask(Method::GET, path))
}

#[test]
fn a_plugin_that_declares_a_library_gets_its_file_with_the_right_type_and_its_own_policy() {
    let (_plugin, shelf, live) = declared();

    let script = through(&live, &shelf, "/demo/@uses/mermaid@11/mermaid.min.js");
    let style = through(&live, &shelf, "/demo/@uses/mermaid@11/style.css");

    assert_eq!(script.status(), StatusCode::OK);
    assert_eq!(script.body(), LIBRARY_CODE);
    assert_eq!(
        script.headers().get("Content-Type").unwrap(),
        "text/javascript; charset=utf-8"
    );
    assert_eq!(
        script.headers().get("Content-Security-Policy").unwrap(),
        mine("demo").as_str()
    );
    assert_ne!(
        script.headers().get("Content-Security-Policy").unwrap(),
        mine("bare").as_str()
    );
    assert_eq!(
        style.headers().get("Content-Type").unwrap(),
        "text/css; charset=utf-8"
    );
}

#[test]
fn a_plugin_that_does_not_declare_the_library_does_not_get_it() {
    let (_plugin, shelf, live) = declared();

    assert_eq!(
        through(&live, &shelf, "/bare/@uses/mermaid@11/mermaid.min.js").status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        through(&live, &shelf, "/nobody/@uses/mermaid@11/mermaid.min.js").status(),
        StatusCode::NOT_FOUND
    );
}

#[test]
fn a_file_or_library_the_table_does_not_name_is_not_found() {
    let (_plugin, shelf, live) = declared();

    for path in [
        "/demo/@uses/mermaid@11/unlisted.js",
        "/demo/@uses/mermaid@11/nothing.js",
        "/demo/@uses/d3@7/mermaid.min.js",
        "/demo/@uses/mermaid@11",
        "/demo/@uses/mermaid@11/",
    ] {
        assert_eq!(
            through(&live, &shelf, path).status(),
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
}

#[test]
fn a_tampered_copy_of_a_library_is_not_found() {
    let (_plugin, shelf, live) = declared();
    std::fs::write(
        shelf.path().join("mermaid@11").join("mermaid.min.js"),
        b"export default 2;",
    )
    .unwrap();

    assert_eq!(
        through(&live, &shelf, "/demo/@uses/mermaid@11/mermaid.min.js").status(),
        StatusCode::NOT_FOUND
    );
}

#[test]
fn a_path_climbing_out_of_a_library_is_not_found() {
    let (_plugin, shelf, live) = declared();

    for path in [
        "/demo/@uses/mermaid@11/../secret.js",
        "/demo/@uses/mermaid@11/%2e%2e/secret.js",
        "/demo/@uses/mermaid@11/..%2fsecret.js",
    ] {
        assert_eq!(
            through(&live, &shelf, path).status(),
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
}

#[test]
fn a_package_file_is_still_served_beside_the_libraries() {
    let (_plugin, shelf, live) = declared();

    assert_eq!(
        through(&live, &shelf, "/demo/app.js").status(),
        StatusCode::OK
    );
}

#[test]
fn a_file_changed_since_its_plugin_was_judged_is_not_served_nor_one_that_was_not_there() {
    let (dir, live) = package();
    let hash = |bytes: &[u8]| tisty_plugin::package::sha256(bytes);
    live.keep([(
        "demo".to_owned(),
        Served {
            folder: dir.path().to_path_buf(),
            uses: Vec::new(),
            files: Some(BTreeMap::from([
                ("app.js".to_owned(), hash(b"1")),
                ("sub/a.css".to_owned(), hash(b"b{}")),
            ])),
            together: false,
        },
    )]);
    assert_eq!(get(&live, "/demo/app.js").status(), StatusCode::OK);
    assert_eq!(get(&live, "/demo/sub/a.css").status(), StatusCode::OK);

    std::fs::write(dir.path().join("app.js"), "2").unwrap();

    assert_eq!(get(&live, "/demo/app.js").status(), StatusCode::NOT_FOUND);
    assert_eq!(
        get(&live, "/demo/index.html").status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(get(&live, "/demo/sub/a.css").status(), StatusCode::OK);
}

#[test]
fn the_script_in_every_frame_names_the_window_its_port_is_for() {
    let said = seal("tauri://localhost", true);
    assert!(said.contains("postMessage('tisty-keys', 'tauri://localhost', [port2])"));
    assert!(!said.contains(WINDOW));
}

#[test]
fn a_frame_whose_hints_ask_no_rule_gets_the_script_that_keeps_them_out_of_its_words() {
    assert!(!seal("tauri://localhost", true).contains("insertAdjacentHTML"));
    let said = seal("tauri://localhost", false);
    assert!(said.starts_with(HINTLESS));
    assert!(said.ends_with(&seal("tauri://localhost", true)));
}

#[test]
fn where_a_frame_could_reach_the_network_only_tistys_own_plugins_are_served() {
    let (dir, live) = package();
    live.guards("main", true);
    let asked = ask(Method::GET, "/demo/index.html");
    let status = |live: &Live, held| serve_in("main", live, &Shelf::EMPTY, &asked, held).status();

    assert_eq!(status(&live, true), StatusCode::OK);
    assert_eq!(status(&live, false), StatusCode::NOT_FOUND);
    live.keep([(
        "demo".to_owned(),
        Served {
            folder: dir.path().to_path_buf(),
            together: true,
            ..Served::default()
        },
    )]);
    assert_eq!(status(&live, false), StatusCode::OK);
}

#[test]
fn a_window_that_could_not_hold_its_frames_is_served_no_plugin() {
    let (_dir, live) = package();
    let asked = ask(Method::GET, "/demo/index.html");
    let status = |window: &str| serve_in(window, &live, &Shelf::EMPTY, &asked, true).status();

    assert_eq!(status("main"), StatusCode::NOT_FOUND);
    live.guards("main", true);
    assert_eq!(status("main"), StatusCode::OK);
    assert_eq!(status("paper-1"), StatusCode::NOT_FOUND);
    live.guards("main", false);
    assert_eq!(status("main"), StatusCode::NOT_FOUND);
}
