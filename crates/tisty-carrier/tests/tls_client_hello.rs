//! What a real reqwest client puts on the wire once the provider is installed. No network: a local socket reads it.

use std::io::Read;
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use rustls::NamedGroup;
use rustls::crypto::CryptoProvider;
use tisty_carrier::tls::{provider, secure_connections};

const KEY_SHARE: u16 = 0x0033;
const SUPPORTED_GROUPS: u16 = 0x000a;

/// A cursor that says `None` instead of panicking when the bytes run out.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(n)?;
        self.0 = tail;
        Some(head)
    }

    fn u8(&mut self) -> Option<usize> {
        Some(usize::from(self.take(1)?[0]))
    }

    fn u16(&mut self) -> Option<u16> {
        let b = self.take(2)?;
        Some(u16::from_be_bytes([b[0], b[1]]))
    }

    fn u24(&mut self) -> Option<usize> {
        let b = self.take(3)?;
        Some((usize::from(b[0]) << 16) | (usize::from(b[1]) << 8) | usize::from(b[2]))
    }
}

struct Hello {
    key_share_groups: Vec<u16>,
    supported_groups: Vec<u16>,
}

/// Reads the groups out of a TLS record that holds one ClientHello.
fn parse_client_hello(record: &[u8]) -> Option<Hello> {
    let mut r = Reader(record);
    (r.u8()? == 0x16).then_some(())?;
    r.take(2)?;
    let len = usize::from(r.u16()?);
    let mut r = Reader(r.take(len)?);
    (r.u8()? == 0x01).then_some(())?;
    let body_len = r.u24()?;
    let mut r = Reader(r.take(body_len)?);
    r.take(2 + 32)?;
    let session = r.u8()?;
    r.take(session)?;
    let suites = usize::from(r.u16()?);
    r.take(suites)?;
    let compression = r.u8()?;
    r.take(compression)?;
    let ext_len = usize::from(r.u16()?);
    let mut ext = Reader(r.take(ext_len)?);
    let mut hello = Hello {
        key_share_groups: Vec::new(),
        supported_groups: Vec::new(),
    };
    while !ext.0.is_empty() {
        let kind = ext.u16()?;
        let size = usize::from(ext.u16()?);
        let mut data = Reader(ext.take(size)?);
        match kind {
            KEY_SHARE => {
                let list = usize::from(data.u16()?);
                let mut list = Reader(data.take(list)?);
                while !list.0.is_empty() {
                    hello.key_share_groups.push(list.u16()?);
                    let share = usize::from(list.u16()?);
                    list.take(share)?;
                }
            }
            SUPPORTED_GROUPS => {
                let list = usize::from(data.u16()?);
                let mut list = Reader(data.take(list)?);
                while !list.0.is_empty() {
                    hello.supported_groups.push(list.u16()?);
                }
            }
            _ => {}
        }
    }
    Some(hello)
}

fn capture_client_hello() -> Vec<u8> {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    let reader = thread::spawn(move || {
        let (mut socket, _) = listener.accept().expect("accept");
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("timeout");
        let mut header = [0u8; 5];
        socket.read_exact(&mut header).expect("record header");
        let len = usize::from(u16::from_be_bytes([header[3], header[4]]));
        let mut record = header.to_vec();
        record.resize(5 + len, 0);
        socket.read_exact(&mut record[5..]).expect("record body");
        record
    });
    // Straight to the socket: a system proxy would take the request elsewhere and leave accept() waiting.
    let http = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .no_proxy()
        .build()
        .expect("client");
    let _ = http.get(format!("https://127.0.0.1:{port}/")).send();
    reader.join().expect("reader")
}

#[test]
fn installing_puts_the_hybrid_first_for_the_whole_process() {
    assert!(secure_connections());
    let installed = CryptoProvider::get_default().expect("installed");
    assert_eq!(installed.kx_groups[0].name(), NamedGroup::X25519MLKEM768);
    assert!(
        provider().install_default().is_err(),
        "the provider is set once per process"
    );
    assert!(secure_connections());
}

#[test]
fn the_client_hello_of_a_real_reqwest_client_offers_the_hybrid_first() {
    assert!(secure_connections());
    let hybrid = u16::from(NamedGroup::X25519MLKEM768);
    let classical = u16::from(NamedGroup::X25519);
    let record = capture_client_hello();
    let hello = parse_client_hello(&record).expect("a parsable ClientHello");
    assert_eq!(
        hello.key_share_groups.first(),
        Some(&hybrid),
        "{hello_groups:?}",
        hello_groups = hello.key_share_groups
    );
    assert_eq!(
        hello.supported_groups.first(),
        Some(&hybrid),
        "{:?}",
        hello.supported_groups
    );
    assert!(
        hello.supported_groups.contains(&classical),
        "the classical fallback is still offered: {:?}",
        hello.supported_groups
    );
}

#[test]
fn a_short_record_is_not_a_client_hello() {
    assert!(parse_client_hello(&[0x16, 3, 1, 0, 40, 1]).is_none());
    assert!(parse_client_hello(&[]).is_none());
}
