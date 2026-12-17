use prefetch_sdk::{Client, Error};
use serde_json::json;
use std::{
    io::{Read, Write},
    net::TcpListener,
    time::Duration,
};

#[tokio::test]
async fn request_and_error() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let client = Client::with_options(
        "test",
        &format!("http://{}", listener.local_addr().unwrap()),
        Duration::from_secs(5),
    )
    .unwrap();
    let server = std::thread::spawn(move || {
        for (route, status, body) in [
            (
                "GET /brand?url=a%26b",
                "200 OK",
                r#"{"data":{"domain":"a"}}"#,
            ),
            (
                "POST /scrape",
                "429 Too Many Requests",
                r#"{"error":"slow down","retryable":true}"#,
            ),
        ] {
            let (mut socket, _) = listener.accept().unwrap();
            let mut input = Vec::new();
            let mut byte = [0];
            while !input.ends_with(b"\r\n\r\n") {
                socket.read_exact(&mut byte).unwrap();
                input.push(byte[0]);
            }
            let headers = String::from_utf8(input).unwrap();
            assert!(headers.starts_with(route));
            assert!(headers.to_lowercase().contains("x-api-key: test"));
            if route.starts_with("POST") {
                let mut payload = [0; 11];
                socket.read_exact(&mut payload).unwrap();
                assert_eq!(&payload, br#"{"url":"x"}"#);
            }
            write!(
                socket,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    assert_eq!(
        client.brand(json!({"url":"a&b"})).await.unwrap()["data"]["domain"],
        "a"
    );
    assert!(matches!(
        client.scrape(json!({"url":"x"})).await,
        Err(Error::Api { status: 429, .. })
    ));
    server.join().unwrap();
}
