use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

const OK: &str = "200 OK";
const MISSING: &str = "404 Not Found";
const BROKEN: &str = "500 Internal Server Error";

fn serving(answers: Vec<(&'static str, &'static str)>) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let at = format!("http://{}/file", listener.local_addr().unwrap());
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    std::thread::spawn(move || {
        for (status, body) in answers {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            counted.fetch_add(1, Ordering::SeqCst);
            let mut request = [0u8; 2048];
            let _ = stream.read(&mut request);
            let said = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(said.as_bytes());
        }
    });
    (at, asked)
}

fn got(at: &str, most: u64) -> Result<Vec<u8>, String> {
    let client = Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap();
    downloaded(&client, at, most, Duration::ZERO)
}

#[test]
fn a_body_within_the_limit_comes_back_whole() {
    let (at, _) = serving(vec![(OK, "hello")]);

    assert_eq!(got(&at, 5).unwrap(), b"hello");
}

#[test]
fn a_body_over_the_limit_is_refused_and_not_asked_again() {
    let (at, asked) = serving(vec![(OK, "hello"), (OK, "hi")]);

    let why = got(&at, 4).unwrap_err();

    assert_eq!(why, "it is over 4 bytes");
    assert_eq!(asked.load(Ordering::SeqCst), 1);
}

#[test]
fn a_missing_file_is_asked_for_once() {
    let (at, asked) = serving(vec![(MISSING, ""), (OK, "late")]);

    let why = got(&at, 1024).unwrap_err();

    assert!(why.contains("404"), "{why}");
    assert_eq!(asked.load(Ordering::SeqCst), 1);
}

#[test]
fn a_server_failing_once_is_asked_again() {
    let (at, asked) = serving(vec![(BROKEN, ""), (OK, "hello")]);

    assert_eq!(got(&at, 1024).unwrap(), b"hello");
    assert_eq!(asked.load(Ordering::SeqCst), 2);
}

#[test]
fn a_server_that_keeps_failing_is_given_up_after_three_tries() {
    let (at, asked) = serving(vec![(BROKEN, ""), (BROKEN, ""), (BROKEN, ""), (OK, "late")]);

    let why = got(&at, 1024).unwrap_err();

    assert!(why.contains("500"), "{why}");
    assert_eq!(asked.load(Ordering::SeqCst), 3);
}

#[test]
fn an_address_nobody_listens_on_is_an_error() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let at = format!("http://{}/file", listener.local_addr().unwrap());
    drop(listener);

    assert!(got(&at, 1024).is_err());
}
