use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;

use serde_json::json;
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;

use super::*;

fn holding(hosts: &[&str]) -> Installed {
    let granted = vec![Grant {
        id: "network.fetch".to_owned(),
        required: false,
        reach: Reach::Hosts(hosts.iter().map(|one| (*one).to_owned()).collect()),
        within: None,
    }];
    Installed {
        id: "weather-board".to_owned(),
        name: "Weather".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Reviewed,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn refused(args: Value) -> Option<Refused> {
    asked(&holding(&["api.example.com"]), &args)
        .err()
        .map(|fault| fault.why)
}

#[test]
fn only_an_approved_host_over_https_on_its_own_port_is_asked() {
    let ok = json!({"url": "https://api.example.com/v1?q=a#part"});
    let one = asked(&holding(&["api.example.com"]), &ok).unwrap();
    assert_eq!(one.url.as_str(), "https://api.example.com/v1?q=a");
    assert_eq!(one.verb, reqwest::Method::GET);

    for url in [
        "http://api.example.com/",
        "https://api.example.com:8443/",
        "https://example.com/",
        "https://other.api.example.com/",
        "https://api.example.com.evil.net/",
        "https://api.example.com./",
        "https://api.example.com@evil.net/",
        "https://user:pass@api.example.com/",
        "https://127.0.0.1/",
        "http://ipc.localhost/",
        "file:///C:/Windows/win.ini",
        "data:text/plain,hi",
    ] {
        assert_eq!(refused(json!({"url": url})), Some(Refused::Denied), "{url}");
    }
}

#[test]
fn without_the_grant_or_any_host_in_it_nothing_is_asked() {
    let args = json!({"url": "https://api.example.com/"});
    let mut none = holding(&["api.example.com"]);
    none.granted.clear();
    assert_eq!(
        asked(&none, &args).err(),
        Some(lacking("network.fetch", tisty_plugin::calls::Ask::Settings).into())
    );
    assert_eq!(
        asked(&holding(&[]), &args).err(),
        Some(lacking("hosts", tisty_plugin::calls::Ask::Never).into())
    );
}

#[test]
fn a_name_for_this_computer_written_into_the_record_is_not_reached() {
    let record = holding(&["ipc.localhost"]);
    let args = json!({"url": "https://ipc.localhost/"});
    assert_eq!(
        asked(&record, &args).err(),
        Some(lacking("hosts", tisty_plugin::calls::Ask::Never).into())
    );
}

#[test]
fn a_redirect_leaves_neither_the_approved_hosts_nor_https() {
    let hosts = ["api.example.com".to_owned(), "cdn.example.com".to_owned()];
    let goes = |at: &str| within(&hosts, &Url::parse(at).unwrap());
    assert!(goes("https://cdn.example.com/file"));
    assert!(!goes("http://cdn.example.com/file"));
    assert!(!goes("https://tracker.example.net/"));
    assert!(!goes("https://192.168.1.1/"));
}

#[test]
fn what_tisty_keeps_to_itself_is_refused_in_a_header() {
    for name in [
        "Host",
        "Cookie",
        "cookie",
        "Content-Length",
        "Transfer-Encoding",
        "User-Agent",
        "Origin",
        "Proxy-Authorization",
        "Sec-Fetch-Site",
        "X-Forwarded-For",
        "bad name",
    ] {
        let args = json!({"url": "https://api.example.com/", "headers": {name: "x"}});
        assert_eq!(refused(args), Some(Refused::Invalid), "{name}");
    }
    let split = json!({"url": "https://api.example.com/", "headers": {"x-a": "a\r\nHost: b"}});
    assert_eq!(refused(split), Some(Refused::Invalid));
    let fine = json!({"url": "https://api.example.com/", "headers": {"Authorization": "Bearer t"}});
    assert_eq!(refused(fine), None);
}

#[test]
fn odd_arguments_are_invalid() {
    let at = "https://api.example.com/";
    let many: serde_json::Map<String, Value> = (0..=MOST_HEADERS)
        .map(|one| (format!("x-{one}"), json!("a")))
        .collect();
    for args in [
        json!({}),
        json!({"url": 3}),
        json!({"url": "not an address"}),
        json!({"url": at, "method": "CONNECT"}),
        json!({"url": at, "method": "get"}),
        json!({"url": at, "body": "x"}),
        json!({"url": at, "method": "POST", "body": {"a": 1}}),
        json!({"url": at, "headers": ["a"]}),
        json!({"url": at, "headers": {"x-a": 1}}),
        json!({"url": at, "headers": many}),
        json!({"url": format!("{at}{}", "a".repeat(tisty_plugin::calls::computer::LONGEST_URL))}),
    ] {
        assert_eq!(refused(args.clone()), Some(Refused::Invalid), "{args:.80}");
    }
    let long = "x".repeat(LONGEST_SENT + 1);
    let sent = json!({"url": at, "method": "POST", "body": long});
    assert_eq!(refused(sent), Some(Refused::TooBig));
}

// Answers one request and gives back what it heard.
fn serving(reply: Vec<u8>) -> (Url, std::thread::JoinHandle<String>) {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}/v1", door.local_addr().unwrap());
    let heard = std::thread::spawn(move || {
        let (mut line, _) = door.accept().unwrap();
        let mut reading = BufReader::new(line.try_clone().unwrap());
        let (mut said, mut length) = (String::new(), 0);
        loop {
            let mut one = String::new();
            reading.read_line(&mut one).unwrap();
            if let Some(size) = one.to_lowercase().strip_prefix("content-length:") {
                length = size.trim().parse().unwrap();
            }
            said.push_str(&one);
            if one == "\r\n" {
                break;
            }
        }
        let mut body = vec![0; length];
        reading.read_exact(&mut body).unwrap();
        said.push_str(&String::from_utf8(body).unwrap());
        let _ = line.write_all(&reply);
        said
    });
    (Url::parse(&at).unwrap(), heard)
}

fn plain() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap()
}

fn asking(url: Url, verb: reqwest::Method, body: Option<&str>) -> Asked {
    Asked {
        plugin: "weather-board".to_owned(),
        verb,
        url,
        headers: HeaderMap::from_iter([(
            HeaderName::from_static("x-key"),
            HeaderValue::from_static("k"),
        )]),
        body: body.map(str::to_owned),
        hosts: Vec::new(),
        secret: None,
    }
}

#[test]
fn the_answer_tells_its_status_its_text_and_only_the_headers_named() {
    let (url, heard) = serving(
        b"HTTP/1.1 201 Created\r\nContent-Type: application/json\r\nSet-Cookie: a=b\r\nX-Inner: 1\r\nContent-Length: 8\r\nConnection: close\r\n\r\n{\"a\": 1}"
            .to_vec(),
    );
    let said = until(
        PATIENCE,
        &|| false,
        sent(
            plain(),
            asking(url, reqwest::Method::POST, Some("hola")),
            None,
        ),
    )
    .unwrap();

    assert_eq!(
        serde_json::to_value(&said).unwrap(),
        json!({
            "status": 201,
            "headers": {"content-type": "application/json"},
            "body": {"text": "{\"a\": 1}", "cut": false},
        })
    );
    let heard = heard.join().unwrap().to_lowercase();
    assert!(heard.starts_with("post /v1 http/1.1"), "{heard}");
    assert!(heard.contains("x-key: k"), "{heard}");
    assert!(heard.ends_with("hola"), "{heard}");
}

#[test]
fn an_answer_past_the_limit_comes_cut() {
    let long = "a".repeat(LONGEST_BODY + 10);
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        long.len()
    );
    let (url, heard) = serving([head.into_bytes(), long.into_bytes()].concat());
    let said = until(
        PATIENCE,
        &|| false,
        sent(plain(), asking(url, reqwest::Method::GET, None), None),
    )
    .unwrap();
    heard.join().unwrap();

    let said = serde_json::to_value(&said).unwrap();
    assert_eq!(said["body"]["cut"], true);
    assert_eq!(said["body"]["text"].as_str().unwrap().len(), LONGEST_BODY);
}

// Says its headers at once and then a letter at a time, for as long as someone listens.
fn dripping() -> (Url, std::thread::JoinHandle<()>) {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}/", door.local_addr().unwrap());
    let heard = std::thread::spawn(move || {
        let (mut line, _) = door.accept().unwrap();
        let _ = line.read(&mut [0; 1024]);
        let _ = line.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 800000\r\n\r\n");
        while line.write_all(b"a").is_ok() {
            std::thread::sleep(Duration::from_millis(20));
        }
    });
    (Url::parse(&at).unwrap(), heard)
}

#[test]
fn an_answer_that_never_ends_is_dropped_at_the_limit_of_the_whole_call() {
    let (url, heard) = dripping();
    let started = Instant::now();
    let patience = Duration::from_millis(600);

    let said = until(
        patience,
        &|| false,
        sent(plain(), asking(url, reqwest::Method::GET, None), None),
    );

    assert_eq!(said, Err(Refused::Failed));
    assert!(started.elapsed() >= patience);
    assert!(started.elapsed() < Duration::from_secs(5));
    heard.join().unwrap();
}

#[test]
fn a_call_stopped_while_its_answer_comes_ends_there_and_lets_go_of_the_line() {
    let (url, heard) = dripping();
    let started = Instant::now();

    let said = until(
        PATIENCE,
        &|| started.elapsed() > Duration::from_millis(300),
        sent(plain(), asking(url, reqwest::Method::GET, None), None),
    );

    assert_eq!(said, Err(Refused::Cancelled));
    assert!(started.elapsed() < Duration::from_secs(5));
    heard.join().unwrap();
}

#[test]
fn a_lookup_that_hangs_is_not_waited_for() {
    let started = Instant::now();
    let said = until(Duration::from_millis(300), &|| false, async {
        let _ = tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_secs(6))).await;
        Ok(())
    });
    assert_eq!(said, Err(Refused::Failed));
    assert!(started.elapsed() < Duration::from_secs(4));
}

#[test]
fn a_call_stopped_before_it_begins_asks_nothing() {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = Url::parse(&format!("http://{}/", door.local_addr().unwrap())).unwrap();
    let said = until(
        PATIENCE,
        &|| true,
        sent(plain(), asking(at, reqwest::Method::GET, None), None),
    );
    assert_eq!(said, Err(Refused::Cancelled));
    door.set_nonblocking(true).unwrap();
    assert!(door.accept().is_err());
}

#[test]
fn only_so_many_requests_are_in_flight_and_one_plugin_never_takes_them_all() {
    static ROOM: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut held: Vec<Place> = (0..MOST_SENDING_EACH)
        .map(|_| Place::taken(&ROOM, "one").unwrap())
        .collect();
    assert_eq!(Place::taken(&ROOM, "one").err(), Some(Refused::Busy));
    for n in held.len()..MOST_SENDING {
        held.push(Place::taken(&ROOM, &format!("other-{n}")).unwrap());
    }
    assert_eq!(Place::taken(&ROOM, "last").err(), Some(Refused::Busy));
    drop(held);
    assert!(Place::taken(&ROOM, "one").is_ok());
    assert!(ROOM.lock().unwrap().is_empty());
    const { assert!(MOST_SENDING * 2 <= super::super::MOST_RUNNING) };
    const { assert!(MOST_SENDING_EACH < MOST_SENDING) };
}

#[test]
fn what_is_wrong_in_a_request_is_named() {
    let at = "https://api.example.com/";
    for (args, field) in [
        (json!({"url": "not an address"}), "url"),
        (json!({"url": at, "method": "get"}), "method"),
        (json!({"url": at, "headers": {"cookie": "a"}}), "headers"),
        (json!({"url": at, "body": "x"}), "body"),
        (json!({"url": at, "verb": "GET"}), "verb"),
    ] {
        let said = asked(&holding(&["api.example.com"]), &args).err();
        assert_eq!(said, Some(Fault::invalid(field)), "{args}");
    }
}

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}

const TOKEN: &str = "ghp_nobody-may-read-this";

fn settings_for(host: &str) -> Vec<Setting> {
    let secret = |id: &str| Setting {
        id: id.to_owned(),
        title: "Token".to_owned(),
        hint: None,
        kind: Kind::Secret {
            host: host.to_owned(),
        },
    };
    let text = Setting {
        kind: Kind::Text {
            default: String::new(),
        },
        ..secret("label")
    };
    vec![secret("token"), text]
}

fn trusted() -> Installed {
    let mut record = holding(&["api.example.com", "cdn.example.com"]);
    record.granted.push(Grant {
        id: "settings.own".to_owned(),
        required: false,
        reach: Reach::Everything,
        within: None,
    });
    record
}

fn call_with(url: &str, secret: Value) -> Result<Asked, Fault> {
    asked(&trusted(), &json!({"url": url, "secret": secret}))
}

fn key_with(private: &Path, url: &str, secret: Value, host: &str) -> Result<Key, Fault> {
    let asked = call_with(url, secret)?;
    let sends = asked.secret.as_ref().unwrap();
    key_of(&asked, sends, &settings_for(host), private)
}

fn saved() -> tempfile::TempDir {
    let private = tempfile::tempdir().unwrap();
    let host = "api.example.com";
    crate::plugin_secrets::keep(private.path(), "weather-board", "token", host, TOKEN).unwrap();
    private
}

const AT: &str = "https://api.example.com/v1";

#[test]
fn a_secret_goes_in_its_header_as_bearer_as_basic_or_whole() {
    let private = saved();
    let header = |secret: Value| {
        let key = key_with(private.path(), AT, secret, "api.example.com").unwrap();
        (
            key.header.to_string(),
            key.value.to_str().unwrap().to_owned(),
        )
    };
    assert_eq!(
        header(json!({"as": "bearer", "setting": "token"})),
        ("authorization".to_owned(), format!("Bearer {TOKEN}"))
    );
    let pair = BASE64_STANDARD.encode(format!("ana:{TOKEN}"));
    assert_eq!(
        header(json!({"as": "basic", "setting": "token", "user": "ana"})),
        ("authorization".to_owned(), format!("Basic {pair}"))
    );
    assert_eq!(
        header(json!({"as": "header", "setting": "token", "name": "x-api-key"})),
        ("x-api-key".to_owned(), TOKEN.to_owned())
    );
}

#[test]
fn a_secret_is_sent_and_neither_the_call_nor_its_header_can_be_written_down_with_it() {
    let private = saved();
    let bearer = json!({"as": "bearer", "setting": "token"});
    let key = key_with(private.path(), AT, bearer.clone(), "api.example.com").unwrap();
    assert!(!format!("{:?}", key.value).contains(TOKEN));
    assert!(!format!("{:?}", call_with(AT, bearer).unwrap()).contains(TOKEN));

    let reply = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let (url, heard) = serving(reply.to_vec());
    let call = asking(url, reqwest::Method::GET, None);
    let said = until(PATIENCE, &|| false, sent(plain(), call, Some(key))).unwrap();
    let heard = heard.join().unwrap();
    assert!(
        heard.contains(&format!("authorization: Bearer {TOKEN}")),
        "{heard}"
    );
    assert!(!heard.lines().next().unwrap().contains(TOKEN));
    assert!(!serde_json::to_string(&said).unwrap().contains(TOKEN));
}

#[test]
fn an_answer_to_a_secret_is_asked_for_whole_and_a_part_only_without_one() {
    for name in ["range", "Range", "if-range", "If-Range"] {
        let with = |more: Value| {
            let mut args = json!({"url": AT, "headers": {name: "bytes=0-99"}});
            if !more.is_null() {
                args["secret"] = more;
            }
            asked(&trusted(), &args)
        };
        let bearer = json!({"as": "bearer", "setting": "token"});
        assert_eq!(
            with(bearer).unwrap_err(),
            Fault::invalid("headers"),
            "{name}"
        );
        assert!(with(Value::Null).is_ok(), "{name}");
    }
}

#[test]
fn a_redirect_takes_no_secret_to_another_host_even_one_the_person_approved() {
    let private = saved();
    let hosts = || vec!["api.example.com".to_owned(), "cdn.example.com".to_owned()];
    let goes = |key: Option<&Key>, at: &str| followed(hosts(), key)(&Url::parse(at).unwrap());
    let other = "https://cdn.example.com/file";
    for secret in [
        json!({"as": "header", "setting": "token", "name": "x-api-key"}),
        json!({"as": "bearer", "setting": "token"}),
    ] {
        let key = key_with(private.path(), AT, secret, "api.example.com").unwrap();
        assert!(goes(Some(&key), "https://api.example.com/moved"));
        assert!(!goes(Some(&key), other));
        assert!(!goes(Some(&key), "http://api.example.com/moved"));
        assert!(!goes(Some(&key), "https://api.example.com:8443/moved"));
    }
    assert!(goes(None, other));
}

#[test]
fn a_secret_goes_only_to_the_host_its_setting_names() {
    let private = saved();
    let bearer = || json!({"as": "bearer", "setting": "token"});
    let elsewhere = key_with(
        private.path(),
        "https://cdn.example.com/v1",
        bearer(),
        "api.example.com",
    );
    assert_eq!(elsewhere.err(), Some(Fault::invalid("secret")));
}

#[test]
fn a_version_that_names_another_host_does_not_inherit_the_secret() {
    let private = saved();
    let bearer = || json!({"as": "bearer", "setting": "token"});
    let moved = key_with(
        private.path(),
        "https://cdn.example.com/v1",
        bearer(),
        "cdn.example.com",
    );
    assert_eq!(moved.err(), Some(unsaved()));
    let back = key_with(private.path(), AT, bearer(), "api.example.com");
    assert_eq!(back.err(), Some(unsaved()));
}

#[test]
fn with_none_saved_the_call_says_so_and_sends_nothing() {
    let private = tempfile::tempdir().unwrap();
    let said = key_with(
        private.path(),
        AT,
        json!({"as": "bearer", "setting": "token"}),
        "api.example.com",
    );
    let fault = said.err().unwrap();
    assert_eq!(fault.why, Refused::Unfit);
    assert_eq!(fault.data, Some(json!({"cause": "unset"})));
    assert_eq!(fault.reason.unwrap().code, "pluginSecretUnsaved");
}

#[test]
fn a_secret_named_wrong_is_invalid() {
    let private = saved();
    for secret in [
        json!({"as": "bearer", "setting": "label"}),
        json!({"as": "bearer", "setting": "nobody"}),
        json!({"as": "bearer"}),
        json!({"as": "bearer", "setting": "token", "value": "x"}),
        json!({"as": "query", "setting": "token"}),
        json!({"as": "basic", "setting": "token"}),
        json!({"as": "basic", "setting": "token", "user": "a:b"}),
        json!({"as": "basic", "setting": "token", "user": "a\nb"}),
        json!({"as": "header", "setting": "token", "name": "Cookie"}),
        json!({"as": "header", "setting": "token", "name": "X-Forwarded-For"}),
        json!({"as": "header", "setting": "token", "name": "bad name"}),
        json!({"as": "header", "setting": "token", "name": "X-GitHub-Api-Version"}),
        json!({"as": "header", "setting": "token", "name": "x-amz-meta-token"}),
        json!({"as": "header", "setting": "token", "name": "idempotency-key"}),
        json!("token"),
    ] {
        let said = key_with(private.path(), AT, secret.clone(), "api.example.com");
        assert_eq!(said.err(), Some(Fault::invalid("secret")), "{secret}");
    }
    let twice = json!({
        "url": AT,
        "headers": {"Authorization": "Bearer mine"},
        "secret": {"as": "bearer", "setting": "token"},
    });
    assert_eq!(
        asked(&trusted(), &twice).err(),
        Some(Fault::invalid("secret"))
    );
}

#[test]
fn without_settings_own_no_secret_is_sent_since_the_person_no_longer_sees_it() {
    let args = json!({"url": AT, "secret": {"as": "bearer", "setting": "token"}});
    assert_eq!(
        asked(&holding(&["api.example.com"]), &args).err(),
        Some(lacking("settings.own", tisty_plugin::calls::Ask::Never).into())
    );
}

#[test]
fn every_header_a_secret_may_go_in_is_one_and_none_of_tistys() {
    for name in ["authorization", "x-api-key", "private-token", "xi-api-key"] {
        let said: SecretSent =
            serde_json::from_value(json!({"as": "header", "setting": "token", "name": name}))
                .unwrap();
        let SecretSent::Header { name: read, .. } = said else {
            panic!("{name}");
        };
        assert_eq!(HeaderName::from_static(read.name()).as_str(), name);
        assert!(!KEPT_BY_TISTY.contains(&name));
    }
}

fn answered(secret: Value, body: &str) -> Fetched {
    answered_with(TOKEN, secret, body)
}

fn answered_with(token: &str, secret: Value, body: &str) -> Fetched {
    let private = tempfile::tempdir().unwrap();
    let host = "api.example.com";
    crate::plugin_secrets::keep(private.path(), "weather-board", "token", host, token).unwrap();
    let key = key_with(private.path(), AT, secret, "api.example.com").unwrap();
    let reply = format!(
        "HTTP/1.1 400 Bad Request\r\nLink: <https://api.example.com/?k={TOKEN}>\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let (url, heard) = serving(reply.into_bytes());
    let call = asking(url, reqwest::Method::GET, None);
    let said = until(PATIENCE, &|| false, sent(plain(), call, Some(key))).unwrap();
    heard.join().unwrap();
    said
}

#[test]
fn a_server_that_repeats_the_secret_does_not_tell_it_to_the_plugin() {
    let bearer = json!({"as": "bearer", "setting": "token"});
    let said = answered(bearer.clone(), &format!("\"Bearer {TOKEN}\" is not valid"));
    assert_eq!(said.body.text, "\"Bearer [secret]\" is not valid");
    assert_eq!(
        said.headers["link"],
        "<https://api.example.com/?k=[secret]>"
    );

    let pair = BASE64_STANDARD.encode(format!("ana:{TOKEN}"));
    let basic = json!({"as": "basic", "setting": "token", "user": "ana"});
    let said = answered(basic, &format!("Basic {pair} or {TOKEN}"));
    assert_eq!(said.body.text, "Basic [secret] or [secret]");
    assert_eq!(answered(bearer, "[1, 2]").body.text, "[1, 2]");
}

#[test]
fn a_secret_is_hidden_as_json_writes_it() {
    let secret = "a\"b\\c and what is left of it\"";
    let hidden = Hidden::of(&How::Whole, secret);
    let told = json!({ "got": secret }).to_string();
    assert_eq!(hidden.out_of(told), r#"{"got":"[secret]"}"#);
}

#[test]
fn where_an_answer_is_stopped_a_guess_at_the_secret_looks_the_same_right_or_wrong() {
    let bearer = json!({"as": "bearer", "setting": "token"});
    let stopped_at = |guess: &str| {
        let wide = (MOST_READ + 1 - guess.len()) / 4;
        let room = MOST_READ + 1 - guess.len() - wide * 4;
        let body = format!(
            "{}{}{guess} and more",
            "x".repeat(room),
            "\u{1f511}".repeat(wide)
        );
        answered(bearer.clone(), &body)
    };
    for upto in [1, 9, TOKEN.len() - 1] {
        let right = stopped_at(&TOKEN[..upto]);
        let wrong = stopped_at(&"#".repeat(upto));
        assert!(right.body.cut && wrong.body.cut);
        assert_eq!(right.body, wrong.body, "{upto}");
        assert!(!right.body.text.contains(&TOKEN[..upto]));
    }
}

#[test]
fn a_host_that_is_down_and_a_refusal_say_nothing_of_the_secret() {
    let private = saved();
    let bearer = json!({"as": "bearer", "setting": "token"});
    let key = key_with(private.path(), AT, bearer.clone(), "api.example.com").unwrap();
    let gone = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", gone.local_addr().unwrap());
    drop(gone);
    let call = asking(Url::parse(&url).unwrap(), reqwest::Method::GET, None);
    let down = until(PATIENCE, &|| false, sent(plain(), call, Some(key))).unwrap_err();
    assert_eq!(down, Refused::Failed);

    let elsewhere = "https://cdn.example.com/v1";
    for refused in [
        key_with(private.path(), elsewhere, bearer.clone(), "api.example.com").err(),
        key_with(private.path(), elsewhere, bearer.clone(), "cdn.example.com").err(),
        key_with(private.path(), AT, bearer, "api.example.com").err(),
    ] {
        let fault = refused.unwrap();
        let said = format!("{fault:?} {:?} {:?}", fault.data, fault.reason);
        assert!(!said.contains(TOKEN), "{said}");
    }
}

#[test]
fn a_password_short_enough_to_be_guessed_is_not_picked_out_of_a_list_of_them() {
    let basic = || json!({"as": "basic", "setting": "token", "user": "ana"});
    let list = "123456 sunshine princess football";
    let said = answered_with("sunshine", basic(), list);
    assert_eq!(said.body.text, list);
    assert_eq!(said.body, answered_with("not on it", basic(), list).body);
}

#[test]
fn a_stopped_answer_does_not_tell_how_long_the_secret_is() {
    let bearer = || json!({"as": "bearer", "setting": "token"});
    let body = "\u{1f511}".repeat(LONGEST_BODY + 10);
    let lengths = [8, 19, 20, 4_000].map(|long| {
        let said = answered_with(&"k".repeat(long), bearer(), &body);
        assert!(said.body.cut);
        said.body.text.len()
    });
    assert_eq!(lengths, [lengths[0]; 4]);
}

#[test]
fn what_always_goes_from_the_end_is_longer_than_any_way_to_write_a_secret() {
    let longest = "\u{1f511}".repeat(LONGEST_SECRET);
    let user = "\u{1f511}".repeat(200);
    assert!(paired(&user, &longest).len() + 3 < LONGEST_HIDDEN);
    assert!(Value::from("\"".repeat(LONGEST_SECRET)).to_string().len() + 3 < LONGEST_HIDDEN);
}
