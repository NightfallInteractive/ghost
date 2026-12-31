use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    thread,
    time::Duration,
};

use ghost_sdk::{Error, hosted::HostedClient};

fn serve(path: &'static str, response: String) -> (HostedClient, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/provider", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut request = BufReader::new(&mut socket);
        let mut line = String::new();
        request.read_line(&mut line).unwrap();
        assert_eq!(line.trim_end(), format!("GET /provider/v1/{path} HTTP/1.1"));
        loop {
            line.clear();
            assert_ne!(request.read_line(&mut line).unwrap(), 0);
            if line == "\r\n" {
                break;
            }
        }
        socket.write_all(response.as_bytes()).unwrap();
    });
    (HostedClient::new(&url).unwrap(), server)
}

fn json(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

#[tokio::test]
async fn reads_status_and_capabilities_from_a_custom_base() {
    let (client, server) = serve(
        "status",
        json(r#"{"data":{"status":"ready","apiVersion":1},"requestId":"status-fixture"}"#),
    );
    let status = client.status().await.unwrap();
    server.join().unwrap();
    assert_eq!(status.data.status, "ready");
    assert_eq!(status.request_id, "status-fixture");

    let (client, server) = serve(
        "capabilities",
        json(
            r#"{"data":{"capabilities":["status","future-capability"],"apiVersion":1},"requestId":"caps-fixture"}"#,
        ),
    );
    let capabilities = client.capabilities().await.unwrap();
    server.join().unwrap();
    assert_eq!(
        capabilities.data.capabilities,
        ["status", "future-capability"]
    );
}

#[tokio::test]
async fn rejects_incompatible_api_versions() {
    let (client, server) = serve(
        "status",
        json(r#"{"data":{"status":"ready","apiVersion":2},"requestId":"fixture"}"#),
    );
    assert!(matches!(
        client.status().await,
        Err(Error::UnsupportedVersion { found: 2 })
    ));
    server.join().unwrap();
}

#[tokio::test]
async fn reports_connection_failure_and_http_unavailability() {
    let socket = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", socket.local_addr().unwrap());
    drop(socket);
    assert!(matches!(
        HostedClient::new(&url).unwrap().status().await,
        Err(Error::Transport | Error::Timeout)
    ));

    let (client, server) = serve(
        "status",
        "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(),
    );
    assert!(matches!(
        client.status().await,
        Err(Error::Http { status: 503 })
    ));
    server.join().unwrap();
}

#[tokio::test]
async fn refuses_redirects_and_oversized_chunked_responses() {
    let (client, server) = serve(
        "status",
        "HTTP/1.1 302 Found\r\nLocation: https://example.invalid\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            .into(),
    );
    assert!(matches!(
        client.status().await,
        Err(Error::Http { status: 302 })
    ));
    server.join().unwrap();

    let body = " ".repeat(17 * 1024);
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n{:x}\r\n{body}\r\n0\r\n\r\n",
        body.len()
    );
    let (client, server) = serve("status", response);
    assert!(matches!(
        client.status().await,
        Err(Error::ResponseTooLarge)
    ));
    server.join().unwrap();
}

#[test]
fn validates_transport_and_base_url_without_connecting() {
    for url in [
        "http://example.org",
        "http://localhost",
        "https://user:password@example.org",
        "https://example.org?token=123",
        "https://example.org/#fragment",
    ] {
        assert!(matches!(HostedClient::new(url), Err(Error::InvalidBaseUrl)));
    }
    assert!(HostedClient::new("https://example.org/provider/").is_ok());
    assert!(HostedClient::new("http://[::1]:8787").is_ok());
    assert!(HostedClient::official().is_ok());
}
