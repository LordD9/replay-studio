use std::net::SocketAddr;

use server::{Config, Error, serve, serve_until};
use store::{Role, Store};

fn config(dir: &std::path::Path, token: Option<&str>) -> Config {
    Config {
        data_dir: dir.to_owned(),
        listen: SocketAddr::from(([0, 0, 0, 0], 0)),
        token: token.map(str::to_owned),
        ffmpeg: server::Ffmpeg::new("ffmpeg"),
        gate: server::Gate::open(),
    }
}

#[tokio::test]
async fn refuses_a_network_address_without_token() {
    let dir = tempfile::tempdir().unwrap();
    let listen: SocketAddr = "0.0.0.0:0".parse().unwrap();
    let result = serve(config(dir.path(), None)).await;
    assert!(matches!(result, Err(Error::OpenOnNetwork(addr)) if addr == listen));
}

#[tokio::test]
async fn serves_on_the_network_once_an_account_exists() {
    let dir = tempfile::tempdir().unwrap();
    Store::open(dir.path()).unwrap().create_first_account("admin", "$argon2id$x", Role::Admin).unwrap();
    assert!(serve_until(config(dir.path(), None), async {}).await.is_ok());
}

#[tokio::test]
async fn serves_on_the_network_with_a_bootstrap_token() {
    let dir = tempfile::tempdir().unwrap();
    assert!(serve_until(config(dir.path(), Some("t")), async {}).await.is_ok());
}
