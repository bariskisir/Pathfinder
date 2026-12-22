use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;

fn read_http_request(stream: &mut TcpStream) -> String {
    let mut reader = BufReader::new(stream);
    let mut raw = String::new();
    let mut content_len = 0usize;
    loop {
        let mut line = String::new();
        let bytes = reader.read_line(&mut line).expect("read header line");
        if bytes == 0 {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("Content-Length")
        {
            content_len = value.trim().parse::<usize>().unwrap_or(0);
        }
        raw.push_str(&line);
        if line == "\r\n" || line == "\n" {
            break;
        }
    }
    if content_len > 0 {
        let mut body = vec![0u8; content_len];
        reader.read_exact(&mut body).expect("read request body");
        raw.push_str(&String::from_utf8_lossy(&body));
    }
    raw
}

pub fn spawn_mock_server(
    expected_requests: usize,
    handler: impl Fn(&str, &str, &str) -> (u16, String) + Send + 'static,
) -> (
    String,
    mpsc::Receiver<(String, String)>,
    thread::JoinHandle<()>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind localhost");
    let addr = listener.local_addr().expect("local addr");
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        for _ in 0..expected_requests {
            let (mut stream, _) = listener.accept().expect("accept");
            let req = read_http_request(&mut stream);
            let first_line = req.lines().next().unwrap_or_default().to_string();
            let path = first_line
                .split_whitespace()
                .nth(1)
                .unwrap_or_default()
                .to_string();
            let _ = tx.send((first_line.clone(), req.clone()));
            let (status, json_body) = handler(&first_line, &path, &req);
            let reason = if status == 401 { "Unauthorized" } else { "OK" };
            let resp = format!(
                "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{json_body}",
                json_body.len()
            );
            stream.write_all(resp.as_bytes()).expect("write response");
            let _ = stream.flush();
            let _ = stream.shutdown(Shutdown::Write);
        }
    });
    (format!("http://{addr}"), rx, handle)
}
