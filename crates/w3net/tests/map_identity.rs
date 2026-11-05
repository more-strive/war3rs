#![cfg(feature = "server")]
use w3net::{Client, Server};

#[tokio::test]
async fn players_and_observers_receive_the_same_map_identity_over_tcp() {
    let hash = w3proto::map_fingerprint(b"map fixture");
    let server = Server::bind_tuned("127.0.0.1:0", 50, 1)
        .await
        .unwrap()
        .with_sim(Box::new(move || {
            w3server::Match::new_3v3().with_map_hash(hash)
        }));
    let addr = server.local_addr().unwrap().to_string();
    let task = tokio::spawn(server.run());
    let player = Client::connect(&addr, "player").await.unwrap();
    let observer = Client::connect_spectate(&addr, "observer").await.unwrap();
    assert_eq!(player.map_hash, hash);
    assert_eq!(observer.map_hash, hash);
    assert!(w3proto::validate_map(player.map_hash, Some(hash)).is_ok());
    assert!(w3proto::validate_map(player.map_hash, None).is_err());
    task.abort();
}
