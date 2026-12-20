use schannel::cert_context::{CertContext, ValidUses};
use schannel::cert_store::CertStore;

use crate::platform::{Current, Roots};

const NAMES_A_SERVER: &str = "1.3.6.1.5.5.7.3.1";

impl Roots for Current {
    const FILLS: bool = true;

    fn turned_down(&self) -> Vec<Vec<u8>> {
        let mut all = of("Disallowed", |_| true);
        all.extend(of("ROOT", |one| !names_a_server(one)));
        all
    }
}

fn names_a_server(one: &CertContext) -> bool {
    match one.valid_uses() {
        Ok(ValidUses::Oids(uses)) => uses.iter().any(|said| said == NAMES_A_SERVER),
        Ok(ValidUses::All) | Err(_) => true,
    }
}

fn of(store: &str, no: impl Fn(&CertContext) -> bool) -> Vec<Vec<u8>> {
    let Ok(store) = CertStore::open_current_user(store) else {
        return Vec::new();
    };
    let found = store.certs().filter(no);
    found.map(|one| one.to_der().to_vec()).collect()
}
