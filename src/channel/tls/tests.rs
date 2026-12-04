//! The mTLS configuration, and every way provisioned bytes can fail to be one.

use std::sync::Arc;

use rustls::crypto::aws_lc_rs::kx_group::{X25519, X25519MLKEM768};
use rustls::crypto::{CryptoProvider, SupportedKxGroup};
use rustls::{ClientConnection, NamedGroup};

use super::{anchors, client_config, identity, provider};
use crate::channel::material::{ANCHORS, CHAIN, KEY, read_dir};
use crate::channel::{connect, server_name};
use crate::test_support::server::Server;
use crate::test_support::{Scratch, mint, only};

/// PEM armour around `body`, so a test can hand the reader something that is
/// shaped like a certificate and is not one.
fn armoured(body: &str) -> String {
    format!("-----BEGIN CERTIFICATE-----\n{body}\n-----END CERTIFICATE-----\n")
}

/// Provisioned material builds a client configuration — the ordinary case, and
/// the one every test below is a refusal of.
#[test]
fn provisioned_material_builds_a_client_configuration() {
    let scratch = Scratch::new();
    let held = mint::provisioned(scratch.path(), "server.example:9000");
    assert!(client_config(&held).is_ok());
}

/// An anchor file that is not there names itself in the refusal.
#[test]
fn anchors_that_are_not_there_refuse_by_name() {
    let scratch = Scratch::new();
    let refusal = anchors(&scratch.join("nowhere.pem")).expect_err("refused");
    assert!(refusal.contains("nowhere.pem"), "{refusal}");
}

/// A file holding no certificate is not an empty trust store — it is a
/// misconfiguration, and a trust store that silently trusted nothing would
/// refuse every server with a handshake error instead of a sentence.
#[test]
fn an_anchor_file_with_no_certificate_in_it_refuses() {
    let scratch = Scratch::new();
    let empty = scratch.join("empty.pem");
    std::fs::write(&empty, b"# nothing here\n").expect("write");
    let refusal = anchors(&empty).expect_err("refused");
    assert!(refusal.contains("no certificate in it"), "{refusal}");
}

/// Armour around bytes that are not base64 fails the read, and armour around
/// base64 that is not a certificate fails the store — two different refusals of
/// the same operator mistake, and both name the file.
#[test]
fn anchor_bytes_that_are_not_a_certificate_refuse() {
    let scratch = Scratch::new();
    let unreadable = scratch.join("unreadable.pem");
    std::fs::write(&unreadable, armoured("not base64 !!!")).expect("write");
    assert!(
        anchors(&unreadable)
            .expect_err("refused")
            .contains("unreadable.pem")
    );

    let undecodable = scratch.join("undecodable.pem");
    // Valid base64, and nothing a certificate parser can do with it.
    std::fs::write(&undecodable, armoured("bm90IGEgY2VydGlmaWNhdGU=")).expect("write");
    assert!(
        anchors(&undecodable)
            .expect_err("refused")
            .contains("undecodable.pem")
    );
}

/// The same three failures on this end's own identity: a chain that is not
/// there, a chain holding no certificate, unreadable armour, and a key that is
/// not there.
#[test]
fn an_identity_that_cannot_be_read_refuses_by_file() {
    let scratch = Scratch::new();
    mint::material(scratch.path());
    let chain = scratch.join(CHAIN);
    let key = scratch.join(KEY);

    let missing = scratch.join("nowhere.pem");
    assert!(
        identity(&missing, &key)
            .expect_err("refused")
            .contains("nowhere.pem")
    );

    let empty = scratch.join("empty.pem");
    std::fs::write(&empty, b"# nothing here\n").expect("write");
    assert!(
        identity(&empty, &key)
            .expect_err("refused")
            .contains("no certificate in it")
    );

    let unreadable = scratch.join("unreadable.pem");
    std::fs::write(&unreadable, armoured("not base64 !!!")).expect("write");
    assert!(
        identity(&unreadable, &key)
            .expect_err("refused")
            .contains("unreadable.pem")
    );

    let keyless = scratch.join("nowhere.key");
    assert!(
        identity(&chain, &keyless)
            .expect_err("refused")
            .contains("nowhere.key")
    );
}

/// A chain and a key that are not each other's refuse at the configuration
/// rather than at the handshake: a foot must learn it cannot authenticate
/// before it dials, not from a server.
#[test]
fn a_chain_and_a_key_that_do_not_match_refuse_before_anything_is_dialled() {
    let scratch = Scratch::new();
    let mut held = mint::provisioned(scratch.path(), "server.example:9000");
    held.key = scratch.join(&format!("{}.key", mint::OPERATOR_NAME));
    let refusal = client_config(&held).expect_err("refused");
    assert!(refusal.contains("client identity"), "{refusal}");
}

/// Anchors that will not read refuse the whole configuration, and say which
/// file — a server nobody can verify is not a server to try dialling.
#[test]
fn a_configuration_with_unreadable_anchors_refuses() {
    let scratch = Scratch::new();
    let mut held = mint::provisioned(scratch.path(), "server.example:9000");
    held.anchors = scratch.join("nowhere.pem");
    let refusal = client_config(&held).expect_err("refused");
    assert!(refusal.contains("nowhere.pem"), "{refusal}");
    assert!(
        scratch.join(ANCHORS).is_file(),
        "the operator's real anchors are untouched"
    );
}

/// The key-exchange group this foot's configuration settles on with a server
/// under `far`: a real listener and a real mTLS handshake, run to its end.
fn agreed(far: Arc<CryptoProvider>) -> NamedGroup {
    let scratch = Scratch::new();
    mint::material(scratch.path());
    let _server = Server::offering(scratch.path(), far);
    let held = read_dir(scratch.path())
        .expect("readable")
        .expect("provisioned");
    let at = held.address.first().expect("the bound address");
    let config = client_config(&held).expect("a configuration");
    let mut conn =
        ClientConnection::new(config, server_name(at).expect("a name")).expect("a client");
    let mut tcp = connect(at).expect("dialled");
    while conn.is_handshaking() {
        conn.complete_io(&mut tcp).expect("the handshake");
    }
    conn.negotiated_key_exchange_group()
        .map(SupportedKxGroup::name)
        .expect("a group")
}

/// **The wire's key exchange is post-quantum first, and an older server is
/// still reached** (bl-9e29). The hybrid group leads what this foot offers; a
/// server offering nothing else is reached on it, so it really is offered; a
/// server offering everything settles on it, so it really is preferred; and a
/// server that predates it and offers only X25519 is reached all the same,
/// because the two ends roll out separately and either may be first.
#[test]
fn the_wire_prefers_the_hybrid_group_and_still_reaches_an_x25519_server() {
    let leads = provider().kx_groups.first().map(|group| group.name());
    assert_eq!(leads, Some(NamedGroup::X25519MLKEM768));
    assert_eq!(agreed(only(X25519MLKEM768)), NamedGroup::X25519MLKEM768);
    assert_eq!(agreed(provider()), NamedGroup::X25519MLKEM768);
    assert_eq!(agreed(only(X25519)), NamedGroup::X25519);
}
