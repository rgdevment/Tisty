use super::*;

fn address(at: &str) -> reqwest::Url {
    reqwest::Url::parse(at).unwrap()
}

#[test]
fn a_redirect_into_this_machine_or_its_network_is_never_followed() {
    for inside in [
        "http://127.0.0.1:8080/",
        "http://10.0.0.1/",
        "http://10.255.3.4/",
        "http://192.168.1.1/",
        "http://192.168.200.7/",
        "http://169.254.169.254/latest",
        "http://[::1]/",
        "http://localhost/",
        "http://localhost:3000/",
    ] {
        assert!(!follows(0, &address(inside)), "{inside}");
    }
}

#[test]
fn a_redirect_to_a_public_address_is_followed_until_the_cap() {
    for outside in ["https://1.1.1.1/", "https://[2606:4700::1111]/"] {
        assert!(follows(0, &address(outside)), "{outside}");
        assert!(follows(REDIRECTS - 1, &address(outside)), "{outside}");
    }
}

#[test]
fn a_client_held_to_https_refuses_any_other_address_before_asking() {
    let refused = client_over_https(Duration::from_secs(1))
        .unwrap()
        .get("http://1.1.1.1/")
        .send()
        .unwrap_err();

    assert!(refused.is_builder(), "{refused:?}");
}

#[test]
fn a_redirect_past_the_cap_is_not_followed_even_to_a_public_address() {
    for outside in ["https://1.1.1.1/", "https://[2606:4700::1111]/"] {
        assert!(!follows(REDIRECTS, &address(outside)), "{outside}");
        assert!(!follows(REDIRECTS + 1, &address(outside)), "{outside}");
        assert!(!follows(usize::MAX, &address(outside)), "{outside}");
    }
}

#[test]
fn an_address_that_only_wears_another_one_is_still_inside() {
    for inside in [
        "http://198.18.0.1/",
        "http://198.19.255.254/",
        "http://192.0.0.1/",
        "http://240.0.0.1/",
        "http://255.255.255.255/",
        "http://[fec0::1]/",
        "http://[64:ff9b::a00:1]/",
        "http://[2002:c0a8:101::1]/",
        "http://[::a00:1]/",
        "http://[::7f00:1]/",
        "http://[64:ff9b:1::1]/",
        "http://[2001:0:4136:e378:8000:63bf:3fff:fdd2]/",
        "http://[2001:db8::1]/",
        "http://[100::1]/",
        "http://[::ffff:0:a00:1]/",
        "http://[fe80::1]/",
        "http://[fd00::1]/",
        "http://[ff02::1]/",
    ] {
        assert!(!reaches_outside(&address(inside)), "{inside}");
    }
}

#[test]
fn a_public_address_wearing_another_one_is_still_outside() {
    for outside in ["http://[64:ff9b::101:101]/", "http://[2002:101:101::1]/"] {
        assert!(reaches_outside(&address(outside)), "{outside}");
    }
}

fn ips(all: &[&str]) -> Vec<IpAddr> {
    all.iter().map(|one| one.parse().unwrap()).collect()
}

#[test]
fn a_name_answering_only_public_addresses_is_pinned_to_exactly_those() {
    for public in ["1.1.1.1", "2606:4700::1111"] {
        let asked = ips(&[public]);
        let pinned = pinned(asked.clone()).unwrap();
        assert_eq!(pinned.iter().map(|one| one.ip()).collect::<Vec<_>>(), asked);
    }
}

#[test]
fn a_name_answering_any_local_address_is_refused() {
    for local in [
        "127.0.0.1",
        "10.0.0.1",
        "192.168.1.1",
        "169.254.169.254",
        "::1",
        "::ffff:127.0.0.1",
        "::ffff:10.0.0.1",
        "64:ff9b::a00:1",
        "fe80::1",
        "fc00::1",
    ] {
        assert!(pinned(ips(&[local])).is_err(), "{local}");
    }
}

#[test]
fn a_name_answering_a_public_and_a_local_address_is_refused() {
    assert!(pinned(ips(&["1.1.1.1", "10.0.0.1"])).is_err());
    assert!(pinned(ips(&["127.0.0.1", "1.1.1.1"])).is_err());
}

#[test]
fn a_name_answering_nothing_is_refused() {
    assert!(pinned(Vec::new()).is_err());
}

fn resolving(answer: &'static [&'static str]) -> Result<Vec<IpAddr>, String> {
    let resolver = Pinned {
        lookup: Arc::new(move |_| Ok(ips(answer))),
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let outcome = runtime.block_on(reqwest::dns::Resolve::resolve(
        &resolver,
        "rebind.test".parse().unwrap(),
    ));
    let outcome = outcome
        .map(|addrs| addrs.map(|one| one.ip()).collect())
        .map_err(|error| error.to_string());
    drop(runtime);
    outcome
}

#[test]
fn the_resolver_hands_back_a_public_answer() {
    assert_eq!(resolving(&["1.1.1.1"]).unwrap(), ips(&["1.1.1.1"]));
}

#[test]
fn the_resolver_refuses_a_local_answer() {
    assert!(resolving(&["127.0.0.1"]).is_err());
}

#[test]
fn the_resolver_refuses_a_mixed_answer() {
    assert!(resolving(&["1.1.1.1", "127.0.0.1"]).is_err());
}

fn nothing_connected(listener: &std::net::TcpListener) {
    listener.set_nonblocking(true).unwrap();
    let error = listener.accept().unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::WouldBlock);
}

#[test]
fn a_name_that_turns_local_after_being_checked_is_never_connected_to() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let calls = std::sync::atomic::AtomicUsize::new(0);
    let lookup: Arc<Lookup> = Arc::new(move |_| {
        let before = calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(ips(if before == 0 {
            &["1.1.1.1"]
        } else {
            &["127.0.0.1"]
        }))
    });
    let checked = lookup("rebind.test").unwrap();
    assert!(checked.iter().all(|one| public_address(*one)));
    let client = client_looking_up(Duration::from_secs(5), lookup).unwrap();
    assert!(
        client
            .get(format!("http://rebind.test:{port}/"))
            .send()
            .is_err()
    );
    nothing_connected(&listener);
}

#[test]
fn a_name_answering_a_public_and_a_local_address_is_never_connected_to() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let lookup: Arc<Lookup> = Arc::new(|_| Ok(ips(&["1.1.1.1", "127.0.0.1"])));
    let client = client_looking_up(Duration::from_secs(5), lookup).unwrap();
    assert!(
        client
            .get(format!("http://rebind.test:{port}/"))
            .send()
            .is_err()
    );
    nothing_connected(&listener);
}

// A certificate for 127.0.0.1 from an issuer nobody knows, which it says is at `http://127.0.0.1:00000/above`.
const NAMES_ONE_ABOVE: &str = "MIIBxDCCAWugAwIBAgIUANRUXxDoF5V3A8x3O6UfMnCZO5EwCgYIKoZIzj0EAwIwETEPMA0GA1UEAwwGTm9ib2R5MCAXDTI2MTIyMDE3NDk1NVoYDzIxMjYxMTI2MTc0OTU1WjAMMQowCAYDVQQDDAF4MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEp5CpIqL9gb0iveLERXFf4cpFwdFqhdxx7j9zW03k6oV+8RXVQkmu0lqAImoVwqtNr37qvZ0S2GhlOum9oLpFaqOBozCBoDAPBgNVHREECDAGhwR/AAABMDgGCCsGAQUFBwEBBCwwKjAoBggrBgEFBQcwAoYcaHR0cDovLzEyNy4wLjAuMTowMDAwMC9hYm92ZTATBgNVHSUEDDAKBggrBgEFBQcDATAdBgNVHQ4EFgQUzjLhdIKgjeItsMKXPRM6d6BdSukwHwYDVR0jBBgwFoAU+AxoY9Ne1LzEc+sSGsAN2FOEv7kwCgYIKoZIzj0EAwIDRwAwRAIgJvvECk3fo5MeOwd0ATCtzxiM5JnhD+H+bvHSaaP0nt8CIDDrPr61fbOwdF3DbJiYtBT8DltwLDoSSnB6w5O6lbS3";

// Signs nothing that holds: the certificate is weighed before what it signs, and no key is kept here.
#[derive(Debug)]
struct NoKey;

impl rustls::sign::SigningKey for NoKey {
    fn choose_scheme(
        &self,
        _: &[rustls::SignatureScheme],
    ) -> Option<Box<dyn rustls::sign::Signer>> {
        Some(Box::new(Self))
    }

    fn algorithm(&self) -> rustls::SignatureAlgorithm {
        rustls::SignatureAlgorithm::ECDSA
    }
}

impl rustls::sign::Signer for NoKey {
    fn sign(&self, _: &[u8]) -> Result<Vec<u8>, rustls::Error> {
        Ok(vec![0; 64])
    }

    fn scheme(&self) -> rustls::SignatureScheme {
        rustls::SignatureScheme::ECDSA_NISTP256_SHA256
    }
}

fn greeting_with(certificate: Vec<u8>) -> (std::net::SocketAddr, std::thread::JoinHandle<bool>) {
    let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = door.local_addr().unwrap();
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let shown = rustls::sign::CertifiedKey::new(vec![certificate.into()], Arc::new(NoKey));
    let config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_cert_resolver(Arc::new(rustls::sign::SingleCertAndKey::from(shown)));
    let met = std::thread::spawn(move || {
        let (mut line, _) = door.accept().unwrap();
        let mut session = rustls::ServerConnection::new(Arc::new(config)).unwrap();
        while session.is_handshaking() {
            if session.complete_io(&mut line).is_err() {
                return false;
            }
        }
        true
    });
    (at, met)
}

#[test]
fn a_certificate_never_sends_anyone_to_the_address_it_names() {
    use base64::Engine;
    let above = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let named = format!("{:05}", above.local_addr().unwrap().port());
    let mut certificate = base64::engine::general_purpose::STANDARD
        .decode(NAMES_ONE_ABOVE)
        .unwrap();
    let place = certificate
        .windows(5)
        .position(|one| one == b"00000")
        .unwrap();
    certificate[place..place + 5].copy_from_slice(named.as_bytes());
    let (at, met) = greeting_with(certificate);

    let said = client(Duration::from_secs(5))
        .unwrap()
        .get(format!("https://{at}/"))
        .send();

    assert!(said.is_err());
    assert!(!met.join().unwrap(), "the server was trusted");
    above.set_nonblocking(true).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    let reached = above.accept();
    assert!(reached.is_err(), "someone asked at the address it names");
}

#[test]
fn this_machine_gives_roots_to_weigh_a_server_against() {
    assert!(!roots().is_empty());
    assert!(client(Duration::from_secs(1)).is_ok());
}

#[test]
fn a_root_this_machine_turned_down_is_never_brought_back() {
    let root = |one: &[u8]| Root::from(one.to_vec());
    let (kept, brought) = (root(b"kept"), root(b"brought"));
    let all = |kept: &[Root], no: &[Vec<u8>], fills| {
        weighed(kept.to_vec(), std::slice::from_ref(&brought), no, fills)
    };
    let one = std::slice::from_ref(&kept);

    assert_eq!(
        all(one, &[], false),
        vec![kept.clone()],
        "its own are enough"
    );
    assert_eq!(all(one, &[], true), vec![brought.clone(), kept.clone()]);
    assert_eq!(all(&[], &[], false), vec![brought.clone()]);
    assert_eq!(all(one, &[b"brought".to_vec()], true), vec![kept.clone()]);
    assert_eq!(all(one, &[b"kept".to_vec()], true), vec![brought.clone()]);
}
