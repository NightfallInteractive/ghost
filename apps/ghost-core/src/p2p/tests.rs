use super::*;

async fn listener(identity: &Identity, peer: &Identity) -> Listener {
    Listener::bind(
        "127.0.0.1:0".parse().unwrap(),
        identity,
        peer.certificate_der().to_vec(),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn trusted_peers_exchange_messages() {
    let alice = Identity::generate().unwrap();
    let bob = Identity::generate().unwrap();
    let listener = listener(&bob, &alice).await;

    let server = async {
        let session = listener.accept().await.unwrap();
        let (session, message) = session.receive().await.unwrap();
        assert_eq!(message, "hello 👋");
        session.send("reply").await.unwrap();
    };
    let client = async {
        let session = connect(
            listener.local_addr().unwrap(),
            &alice,
            bob.certificate_der().to_vec(),
        )
        .await
        .unwrap();
        let session = session.send("hello 👋").await.unwrap();
        let (_, message) = session.receive().await.unwrap();
        assert_eq!(message, "reply");
    };
    tokio::join!(server, client);
}

#[tokio::test]
async fn listener_rejects_untrusted_client() {
    let alice = Identity::generate().unwrap();
    let bob = Identity::generate().unwrap();
    let stranger = Identity::generate().unwrap();
    let listener = listener(&bob, &alice).await;

    let (server, _) = tokio::join!(
        listener.accept(),
        connect(
            listener.local_addr().unwrap(),
            &stranger,
            bob.certificate_der().to_vec()
        ),
    );
    assert!(server.is_err());
}

#[tokio::test]
async fn connector_rejects_untrusted_server() {
    let alice = Identity::generate().unwrap();
    let bob = Identity::generate().unwrap();
    let stranger = Identity::generate().unwrap();
    let listener = listener(&bob, &alice).await;

    let (_, client) = tokio::join!(
        listener.accept(),
        connect(
            listener.local_addr().unwrap(),
            &alice,
            stranger.certificate_der().to_vec()
        ),
    );
    assert!(client.is_err());
}

#[tokio::test]
async fn receiver_rejects_oversized_frame_from_authenticated_peer() {
    let alice = Identity::generate().unwrap();
    let bob = Identity::generate().unwrap();
    let listener = listener(&bob, &alice).await;

    let server = async {
        let session = listener.accept().await.unwrap();
        assert!(matches!(session.receive().await, Err(error)
            if error.downcast_ref::<io::Error>().unwrap().kind() == io::ErrorKind::InvalidData));
    };
    let client = async {
        let mut session = connect(
            listener.local_addr().unwrap(),
            &alice,
            bob.certificate_der().to_vec(),
        )
        .await
        .unwrap();
        // Omit the payload to check that the length alone triggers rejection.
        session
            .0
            .write_u32(MAX_MESSAGE_BYTES as u32 + 1)
            .await
            .unwrap();
        session.0.flush().await.unwrap();
    };
    tokio::join!(server, client);
}
