//! Handshakes between two in-memory rustls ends: the hybrid with a server that knows it, X25519 with one that does not.

use std::sync::Arc;

use rcgen::generate_simple_self_signed;
use rustls::crypto::{CryptoProvider, aws_lc_rs};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use rustls::{
    ClientConfig, ClientConnection, NamedGroup, RootCertStore, ServerConfig, ServerConnection,
};
use tisty_carrier::tls::provider;

fn negotiate(server_provider: CryptoProvider) -> (NamedGroup, rustls::ProtocolVersion) {
    negotiate_over(server_provider, rustls::DEFAULT_VERSIONS)
}

fn negotiate_over(
    server_provider: CryptoProvider,
    server_versions: &[&'static rustls::SupportedProtocolVersion],
) -> (NamedGroup, rustls::ProtocolVersion) {
    let certified = generate_simple_self_signed(vec!["localhost".to_string()]).expect("cert");
    let cert = CertificateDer::from(certified.cert.der().to_vec());
    let key = PrivateKeyDer::try_from(certified.signing_key.serialize_der()).expect("key");

    let mut roots = RootCertStore::empty();
    roots.add(cert.clone()).expect("root");
    let client_config = ClientConfig::builder_with_provider(Arc::new(provider()))
        .with_safe_default_protocol_versions()
        .expect("versions")
        .with_root_certificates(roots)
        .with_no_client_auth();
    let server_config = ServerConfig::builder_with_provider(Arc::new(server_provider))
        .with_protocol_versions(server_versions)
        .expect("versions")
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .expect("server config");

    let name = ServerName::try_from("localhost").expect("name");
    let mut client = ClientConnection::new(Arc::new(client_config), name).expect("client");
    let mut server = ServerConnection::new(Arc::new(server_config)).expect("server");
    let mut guard = 0;
    while client.is_handshaking() || server.is_handshaking() {
        guard += 1;
        assert!(guard < 20, "the handshake did not settle");
        let mut wire = Vec::new();
        while client.wants_write() {
            client.write_tls(&mut wire).expect("client writes");
        }
        server.read_tls(&mut wire.as_slice()).expect("server reads");
        server.process_new_packets().expect("server processes");
        let mut back = Vec::new();
        while server.wants_write() {
            server.write_tls(&mut back).expect("server writes");
        }
        client.read_tls(&mut back.as_slice()).expect("client reads");
        client.process_new_packets().expect("client processes");
    }
    let group = client.negotiated_key_exchange_group().expect("a group");
    (group.name(), client.protocol_version().expect("a version"))
}

#[test]
fn a_server_that_only_knows_x25519_still_gets_a_connection() {
    let mut server = aws_lc_rs::default_provider();
    server.kx_groups = vec![aws_lc_rs::kx_group::X25519];
    let (group, version) = negotiate(server);
    assert_eq!(group, NamedGroup::X25519);
    assert_eq!(version, rustls::ProtocolVersion::TLSv1_3);
}

#[test]
fn a_server_with_the_same_provider_negotiates_the_hybrid() {
    let (group, version) = negotiate(provider());
    assert_eq!(group, NamedGroup::X25519MLKEM768);
    assert_eq!(version, rustls::ProtocolVersion::TLSv1_3);
}

#[test]
fn a_server_with_only_nist_curves_asks_again_and_gets_one() {
    let mut server = aws_lc_rs::default_provider();
    server.kx_groups = vec![aws_lc_rs::kx_group::SECP384R1];
    let (group, version) = negotiate(server);
    assert_eq!(group, NamedGroup::secp384r1);
    assert_eq!(version, rustls::ProtocolVersion::TLSv1_3);
}

#[test]
fn a_server_that_only_speaks_tls_1_2_still_gets_a_connection() {
    let (group, version) =
        negotiate_over(aws_lc_rs::default_provider(), &[&rustls::version::TLS12]);
    // The hybrid exists only in TLS 1.3; here the server picks a classical curve it prefers.
    assert_ne!(group, NamedGroup::X25519MLKEM768);
    assert_eq!(version, rustls::ProtocolVersion::TLSv1_2);
}
