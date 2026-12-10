//! Evidence from the real hosts the app talks to. By hand only: it needs the network.

use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use rustls::crypto::CryptoProvider;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection};
use rustls_platform_verifier::BuilderVerifierExt;
use tisty_carrier::tls::secure_connections;

const HOSTS: [&str; 9] = [
    "www.googleapis.com",
    "oauth2.googleapis.com",
    "graph.microsoft.com",
    "login.microsoftonline.com",
    "raw.githubusercontent.com",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "tisty.cl",
];

fn handshake(host: &str, config: &Arc<ClientConfig>) -> Result<String, String> {
    let name = ServerName::try_from(host.to_string()).map_err(|e| e.to_string())?;
    let mut tcp = TcpStream::connect((host, 443)).map_err(|e| format!("connect: {e}"))?;
    tcp.set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    tcp.set_write_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    let mut conn = ClientConnection::new(config.clone(), name).map_err(|e| e.to_string())?;
    while conn.is_handshaking() {
        conn.complete_io(&mut tcp)
            .map_err(|e| format!("handshake: {e}"))?;
    }
    let group = conn
        .negotiated_key_exchange_group()
        .map_or_else(|| "unknown".to_string(), |g| format!("{:?}", g.name()));
    let version = conn
        .protocol_version()
        .map_or_else(|| "unknown".to_string(), |v| format!("{v:?}"));
    Ok(format!("{group}  {version}"))
}

#[test]
#[ignore = "reaches the real hosts; run by hand: cargo test -p tisty-carrier --features net --test tls_live -- --ignored --nocapture"]
fn every_host_the_app_talks_to_completes_a_handshake_and_answers() {
    assert!(secure_connections());
    let provider = CryptoProvider::get_default().expect("installed").clone();
    let config = Arc::new(
        ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("versions")
            .with_platform_verifier()
            .expect("verifier")
            .with_no_client_auth(),
    );
    let http = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .expect("client");
    let mut failures = Vec::new();
    for host in HOSTS {
        match handshake(host, &config) {
            Ok(line) => println!("{host:<32} {line}"),
            Err(e) => {
                println!("{host:<32} FAILED {e}");
                failures.push(format!("{host} handshake: {e}"));
            }
        }
        match http.get(format!("https://{host}/")).send() {
            Ok(answer) => println!("{host:<32} HTTP {}", answer.status().as_u16()),
            Err(e) => {
                let said = e.without_url();
                println!("{host:<32} HTTP FAILED {said}");
                failures.push(format!("{host} http: {said}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
