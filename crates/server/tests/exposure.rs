use std::net::SocketAddr;

use server::{Config, Error, serve};

#[tokio::test]
async fn refuses_a_network_address_without_token() {
    let dir = tempfile::tempdir().unwrap();
    let listen: SocketAddr = "0.0.0.0:0".parse().unwrap();
    let result =
        serve(Config { data_dir: dir.path().to_owned(), listen, token: None, ffmpeg: server::Ffmpeg::new("ffmpeg") })
            .await;
    assert!(matches!(result, Err(Error::OpenOnNetwork(addr)) if addr == listen));
}
