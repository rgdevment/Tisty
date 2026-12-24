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
        sent(plain(), asking(url, reqwest::Method::POST, Some("hola"))),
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
        sent(plain(), asking(url, reqwest::Method::GET, None)),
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
        sent(plain(), asking(url, reqwest::Method::GET, None)),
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
        sent(plain(), asking(url, reqwest::Method::GET, None)),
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
        sent(plain(), asking(at, reqwest::Method::GET, None)),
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
