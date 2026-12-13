//! The certificates a TLS connection trusts (internet radio, files on web
//! servers - [`crate::net`] - and the update - [`crate::update`]).
//!
//! Two builds, by Cargo feature:
//!
//! * `webpki-roots` (a default feature, our releases): Mozilla's roots as
//!   the `webpki-roots` crate has them, built into the program - the same
//!   on every system.
//! * `system-certs` (distribution builds): the system's certificate store,
//!   the PEM bundle its package of CA certificates keeps up to date -
//!   `SSL_CERT_FILE` if set, else the first of [`BUNDLES`] there - and the
//!   files of every folder in `SSL_CERT_DIR`. Without `webpki-roots` the
//!   `webpki-roots` crate is not built at all. Read once, at the first
//!   connection.
//!
//! With both, the system's store is used. A build with neither does not
//! compile (it could reach no https server).

#[cfg(not(any(feature = "webpki-roots", feature = "system-certs")))]
compile_error!(
    "axross-amp needs the feature webpki-roots (the default) or system-certs: \
     the certificates its https connections trust"
);

/// The system bundles looked for, in this order (the paths the CA
/// certificate packages of Debian / Ubuntu / Arch / Gentoo / NixOS, Fedora /
/// RHEL, openSUSE, Alpine / macOS / the BSDs install).
pub const BUNDLES: [&str; 9] = [
    "/etc/ssl/certs/ca-certificates.crt",
    "/etc/pki/ca-trust/extracted/pem/tls-ca-bundle.pem",
    "/etc/pki/tls/certs/ca-bundle.crt",
    "/etc/ssl/ca-bundle.pem",
    "/var/lib/ca-certificates/ca-bundle.pem",
    "/etc/pki/tls/cacert.pem",
    "/etc/ssl/cert.pem",
    "/usr/local/etc/ssl/cert.pem",
    "/usr/local/share/certs/ca-root-nss.crt",
];

/// A bundle or a folder's file larger than this is not read (a system
/// bundle is about 250 KB).
pub const MAX_BUNDLE_BYTES: u64 = 16 << 20;
/// At most this many files of an `SSL_CERT_DIR` folder are read.
const MAX_DIR_FILES: usize = 4096;

/// The agent's configuration with the certificates this build trusts.
#[cfg(not(feature = "system-certs"))]
pub fn trusted(
    builder: ureq::config::ConfigBuilder<ureq::typestate::AgentScope>,
) -> ureq::config::ConfigBuilder<ureq::typestate::AgentScope> {
    // (webpki-roots: ureq's own default)
    builder
}

/// The agent's configuration with the certificates this build trusts.
#[cfg(feature = "system-certs")]
pub fn trusted(
    builder: ureq::config::ConfigBuilder<ureq::typestate::AgentScope>,
) -> ureq::config::ConfigBuilder<ureq::typestate::AgentScope> {
    use std::sync::{Arc, OnceLock};
    use ureq::tls::{RootCerts, TlsConfig};
    static ROOTS: OnceLock<Arc<Vec<ureq::tls::Certificate<'static>>>> = OnceLock::new();
    let roots = ROOTS.get_or_init(|| {
        let file = std::env::var_os("SSL_CERT_FILE").map(std::path::PathBuf::from);
        let dirs = std::env::var_os("SSL_CERT_DIR")
            .map(|d| std::env::split_paths(&d).collect::<Vec<_>>())
            .unwrap_or_default();
        let found = system_roots(file.as_deref(), &dirs, &BUNDLES);
        if found.is_empty() {
            crate::say!(
                "axross-amp: no system CA certificates found (SSL_CERT_FILE, SSL_CERT_DIR, {}): \
                 https connections will fail",
                BUNDLES.join(", ")
            );
        }
        Arc::new(found)
    });
    builder.tls_config(
        TlsConfig::builder()
            .root_certs(RootCerts::Specific(roots.clone()))
            .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .build(),
    )
}

/// The certificates of the system's store: *file* (`SSL_CERT_FILE`) if
/// given, else the first of *bundles* that is there; and every file of
/// *dirs* (`SSL_CERT_DIR`). What cannot be read or parsed is left out.
pub fn system_roots(
    file: Option<&std::path::Path>,
    dirs: &[std::path::PathBuf],
    bundles: &[&str],
) -> Vec<ureq::tls::Certificate<'static>> {
    let mut out = Vec::new();
    let bundle = match file {
        Some(f) => Some(f.to_path_buf()),
        None => bundles
            .iter()
            .map(std::path::PathBuf::from)
            .find(|p| p.is_file()),
    };
    if let Some(bundle) = bundle {
        read_pem(&bundle, &mut out);
    }
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        let mut files: Vec<_> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .take(MAX_DIR_FILES)
            .collect();
        files.sort();
        for f in files {
            read_pem(&f, &mut out);
        }
    }
    out
}

/// The certificates of one PEM file, added to *out* (none from a file too
/// large, unreadable or without any).
fn read_pem(path: &std::path::Path, out: &mut Vec<ureq::tls::Certificate<'static>>) {
    use std::io::Read;
    let Ok(file) = std::fs::File::open(path) else {
        return;
    };
    let mut bytes = Vec::new();
    if file
        .take(MAX_BUNDLE_BYTES + 1)
        .read_to_end(&mut bytes)
        .is_err()
        || bytes.len() as u64 > MAX_BUNDLE_BYTES
    {
        return;
    }
    out.extend(ureq::tls::parse_pem(&bytes).filter_map(|item| match item {
        Ok(ureq::tls::PemItem::Certificate(c)) => Some(c),
        _ => None,
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    // (a self-signed certificate made for this test only)
    const PEM: &str = "-----BEGIN CERTIFICATE-----
MIIBeTCCAR+gAwIBAgIUFGlC35qOd0pLLi9YKCKrcifbtC4wCgYIKoZIzj0EAwIw
EjEQMA4GA1UEAwwHdGVzdC1jYTAeFw0yNjEyMTMwNzU2MjVaFw0zNjEyMTAwNzU2
MjVaMBIxEDAOBgNVBAMMB3Rlc3QtY2EwWTATBgcqhkjOPQIBBggqhkjOPQMBBwNC
AARsA/nnbBpUeRfMj6OqjkBx0h0usWawm5mrm111+LQ0BppCw8VTg++HEQKX2hXS
PaEIGL5Knol2wp4rzahlDQOWo1MwUTAdBgNVHQ4EFgQUcZ2SLgV80ur4daPKqvpY
fj8OlkcwHwYDVR0jBBgwFoAUcZ2SLgV80ur4daPKqvpYfj8OlkcwDwYDVR0TAQH/
BAUwAwEB/zAKBggqhkjOPQQDAgNIADBFAiEAyvWJWJKB8flj28ci/b2fbrkPdEfe
GBCUVqcM8MRJiQ4CID+RF0AB3tjGOK/FHpuH0r+ufhuYM82DqQYK6P30FzJS
-----END CERTIFICATE-----
";

    fn dir(name: &str) -> crate::testdir::Scratch {
        crate::testdir::Scratch::new(name)
    }

    #[test]
    fn the_first_bundle_there_is_read() {
        let d = dir("tls-bundles");
        let second = d.join("second.pem");
        std::fs::write(&second, format!("junk\n{PEM}{PEM}")).unwrap();
        let missing = d.join("missing.pem");
        let bundles = [missing.to_str().unwrap(), second.to_str().unwrap()];
        assert_eq!(system_roots(None, &[], &bundles).len(), 2);
    }

    #[test]
    fn ssl_cert_file_wins_and_ssl_cert_dir_adds() {
        let d = dir("tls-env");
        let own = d.join("own.pem");
        std::fs::write(&own, PEM).unwrap();
        let other = d.join("other.pem");
        std::fs::write(&other, format!("{PEM}{PEM}{PEM}")).unwrap();
        let certs = d.join("certs");
        std::fs::create_dir_all(&certs).unwrap();
        std::fs::write(certs.join("a.pem"), PEM).unwrap();
        std::fs::write(certs.join("b.txt"), "no certificate").unwrap();
        let bundles = [other.to_str().unwrap()];
        assert_eq!(system_roots(Some(&own), &[], &bundles).len(), 1);
        assert_eq!(system_roots(Some(&own), &[certs], &bundles).len(), 2);
    }

    #[test]
    fn nothing_there_is_nothing_trusted() {
        let d = dir("tls-none");
        let missing = d.join("missing.pem");
        assert!(system_roots(None, &[d.join("nope")], &[missing.to_str().unwrap()]).is_empty());
    }

    #[test]
    fn a_huge_file_is_not_read() {
        let d = dir("tls-huge");
        let big = d.join("big.pem");
        let mut text = PEM.repeat(1 + (MAX_BUNDLE_BYTES as usize) / PEM.len());
        text.push_str(PEM);
        std::fs::write(&big, text).unwrap();
        assert!(system_roots(Some(&big), &[], &[]).is_empty());
    }
}
