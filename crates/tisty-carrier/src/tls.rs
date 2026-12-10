use rustls::NamedGroup;
use rustls::crypto::{CryptoProvider, aws_lc_rs};

/// X25519 and ML-KEM-768 together: a connection recorded today stays closed to a quantum computer later,
/// and stays as safe as X25519 alone if ML-KEM ever falls.
pub const FIRST: NamedGroup = NamedGroup::X25519MLKEM768;

/// aws-lc-rs with the hybrid exchange first; the classical ones stay behind it for a server that does not know it yet.
pub fn provider() -> CryptoProvider {
    let mut provider = aws_lc_rs::default_provider();
    provider.kx_groups.retain(|group| group.name() != FIRST);
    provider
        .kx_groups
        .insert(0, aws_lc_rs::kx_group::X25519MLKEM768);
    provider
}

/// Sets the provider for the whole process, before anything connects: every client reads it from there.
/// Left unset, the updater sets `ring` on its first check, which knows no hybrid exchange,
/// and every client built after it would follow. Says whether the hybrid goes first now.
pub fn secure_connections() -> bool {
    let _ = provider().install_default();
    hybrid_first()
}

pub fn hybrid_first() -> bool {
    CryptoProvider::get_default().is_some_and(|provider| {
        provider
            .kx_groups
            .first()
            .is_some_and(|group| group.name() == FIRST)
    })
}

#[cfg(test)]
#[path = "tls_test.rs"]
mod tests;
