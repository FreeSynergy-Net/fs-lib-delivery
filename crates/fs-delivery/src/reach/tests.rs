//! The client against a loopback server.
//!
//! Pattern: Test Double (Fake) – a loopback server stands in for the remote host.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;

/// Answers `/ok` with 200 and every other path with a redirect to `to(path)`.
async fn serve(to: fn(&str, u16) -> String) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut buffer = [0_u8; 4096];
            let n = stream.read(&mut buffer).await.unwrap_or(0);
            let request = String::from_utf8_lossy(&buffer[..n]).into_owned();
            let path = request.split(' ').nth(1).unwrap_or("/").to_owned();
            let answer = if path == "/ok" {
                let referer = request.to_ascii_lowercase().contains("referer:");
                let status = if referer { "400 Referer" } else { "200 OK" };
                format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            } else {
                format!(
                    "HTTP/1.1 302 Found\r\nLocation: {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    to(&path, port)
                )
            };
            let _ = stream.write_all(answer.as_bytes()).await;
        }
    });
    port
}

fn reach() -> HttpReach {
    let rules = RemoteRules::default();
    let agent = UserAgent::parse("FreeSynergy-test/0.1", &rules).unwrap();
    HttpReach::new(&rules, &agent).unwrap()
}

#[tokio::test]
async fn a_redirect_on_the_same_host_is_followed_without_a_referer() {
    let port = serve(|_, _| "/ok".into()).await;
    let url = format!("http://127.0.0.1:{port}/a?token=secret");
    let answer = reach().client.get(url).send().await.unwrap();
    assert_eq!(answer.status().as_u16(), 200);
}

#[tokio::test]
async fn a_redirect_to_another_host_and_an_endless_one_are_refused() {
    let away = serve(|_, port| format!("http://localhost:{port}/ok")).await;
    let around = serve(|path, _| format!("{path}x")).await;
    for port in [away, around] {
        let url = format!("http://127.0.0.1:{port}/a");
        let error = reach().client.get(url).send().await.unwrap_err();
        assert!(error.is_redirect(), "{error:?}");
    }
}
